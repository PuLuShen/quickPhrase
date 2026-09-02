use crate::config::error::ConfigError;
use crate::config::hotkey::normalize_hotkey;
use crate::config::models::{
    Config, ContentItem, HotkeyConfig, HotkeyType, LOCAL_USER_ID, PhraseItem, UserData,
};
use crate::config::validation::ValidationError;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::thread::JoinHandle;
use uuid::Uuid;

pub struct ConfigManager {
    config: Config,
    config_path: PathBuf,
    /// 配置保存任务的发送端
    /// 通过单写线程串行处理保存请求，保证：
    /// 1. 写入顺序与调用顺序一致（FIFO）
    /// 2. 无并发写入竞争（单消费者）
    ///
    /// 使用 `Option<Sender>` 包装以便在 `shutdown()` 时通过 `take()` 显式 drop sender，
    /// 触发写线程退出 `for json in save_rx` 循环。
    save_sender: StdMutex<Option<Sender<String>>>,
    /// 后台保存线程的句柄，用于在 `shutdown()` 时 join 线程，
    /// 等待所有 pending 任务处理完毕后线程退出。
    ///
    /// 注：在 `shutdown()` 中被读取，未调用 `shutdown()` 时为 dead code，
    /// 这里加 `#[allow(dead_code)]` 以避免应用未接入 shutdown 时产生的告警。
    #[allow(dead_code)]
    save_handle: StdMutex<Option<JoinHandle<()>>>,
    /// 写线程共享的配置文件路径
    /// 通过 `Arc<StdMutex<PathBuf>>` 与后台写线程共享，
    /// 当 `change_config_path` 切换路径时，写线程会从该共享路径读取最新值，
    /// 避免 change_config_path 后写线程仍写入旧路径。
    write_path: Arc<StdMutex<PathBuf>>,
}

impl ConfigManager {
    pub fn new(config_path: Option<PathBuf>) -> Self {
        let config_path = config_path.unwrap_or_else(Self::resolve_config_path);

        crate::migration::migrate_config(&config_path);

        let config = Self::load_config(&config_path);

        // 创建单写线程：通过 mpsc channel 串行处理保存请求
        // 这样多次快速调用 save() 也能保证按调用顺序写入磁盘
        let (save_tx, save_rx) = mpsc::channel::<String>();
        // 写线程通过共享的 Arc<StdMutex<PathBuf>> 读取当前配置路径，
        // 这样 change_config_path 后写线程能立即感知新路径，避免写旧路径
        let write_path = Arc::new(StdMutex::new(config_path.clone()));
        let write_path_for_thread = Arc::clone(&write_path);
        let handle = std::thread::spawn(move || {
            for json in save_rx {
                // 每次写入前从共享路径读取最新值
                let current_path = match write_path_for_thread.lock() {
                    Ok(guard) => guard.clone(),
                    Err(_) => {
                        log::error!("write_path 锁中毒，无法读取配置路径，跳过本次保存");
                        continue;
                    }
                };
                if let Err(e) = Self::atomic_write(&current_path, &json) {
                    log::warn!("后台保存配置失败: {}", e);
                }
            }
        });

        let mut manager = Self {
            config,
            config_path,
            save_sender: StdMutex::new(Some(save_tx)),
            save_handle: StdMutex::new(Some(handle)),
            write_path,
        };

        manager.ensure_version();
        manager.ensure_local_user();
        manager.ensure_system_defaults();
        manager.init_default_phrases();
        manager.ensure_content_format();
        manager.ensure_phrase_orders();
        manager.ensure_hotkey_fix();
        manager.ensure_hotkeys();

        manager
    }

    /// 补齐不会作为普通分类记录保存的系统分类默认值。
    fn ensure_system_defaults(&mut self) {
        let mut changed = false;
        if let Some(user_data) = self.get_current_user_data_mut() {
            if user_data.default_category_id.is_empty()
                || user_data.default_category_id == "uncategorized"
            {
                user_data.default_category_id = "favorite".to_string();
                changed = true;
            }
        }
        if changed {
            self.save();
        }
    }

    /// 解析最终生效的配置文件路径：
    /// 1. 迁移旧版数据目录（%LOCALAPPDATA%\QuickPhrase）到默认数据目录（exe 同级 QuickPhrase）
    /// 2. 若 config.json 中配置了自定义 data_path，则切换到自定义数据目录（最多迭代 3 层）
    fn resolve_config_path() -> PathBuf {
        let mut current = crate::config::paths::migrate_legacy_data();
        for _ in 0..3 {
            let config_path = current.join("config.json");
            match crate::config::paths::read_custom_data_path(&config_path) {
                Some(custom) if !custom.is_empty() => {
                    let custom_dir = PathBuf::from(custom);
                    if custom_dir == current {
                        break;
                    }
                    // 新位置尚无配置文件时，把当前配置复制过去，保证配置连续
                    let custom_config = custom_dir.join("config.json");
                    if !custom_config.exists() {
                        let _ = fs::create_dir_all(&custom_dir);
                        if config_path.exists() {
                            let _ = fs::copy(&config_path, &custom_config);
                        }
                    }
                    current = custom_dir;
                }
                _ => break,
            }
        }
        current.join("config.json")
    }

    /// 当前生效的数据根目录（config.json 所在目录）
    pub fn data_dir(&self) -> PathBuf {
        self.config_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    }

    /// 备份目录（数据根目录/backups）
    pub fn backup_dir(&self) -> PathBuf {
        self.data_dir().join("backups")
    }

    /// 日志目录（数据根目录/logs）
    pub fn log_dir(&self) -> PathBuf {
        self.data_dir().join("logs")
    }

    fn load_config(path: &PathBuf) -> Config {
        if path.exists() {
            if let Ok(content) = fs::read_to_string(path) {
                if let Ok(config) = serde_json::from_str(&content) {
                    return config;
                }
            }
        }
        Config::default()
    }

    /// 从当前 config.json 重新加载内存配置。读取或解析失败时保留现有数据。
    pub fn reload_from_disk(&mut self) -> Result<(), String> {
        let content = fs::read_to_string(&self.config_path)
            .map_err(|e| format!("读取 config.json 失败: {}", e))?;
        let config: Config = serde_json::from_str(&content)
            .map_err(|e| format!("解析 config.json 失败: {}", e))?;
        self.config = config;
        self.ensure_version();
        self.ensure_local_user();
        self.ensure_system_defaults();
        self.ensure_content_format();
        self.ensure_phrase_orders();
        self.ensure_hotkey_fix();
        self.ensure_hotkeys();
        Ok(())
    }

    fn ensure_version(&mut self) {
        if self.config.version.is_none() {
            self.config.version = Some(crate::migration::CURRENT_VERSION.to_string());
            self.save();
        }
    }

    /// 保存配置到文件（忽略错误，用于内部调用）
    /// 通过 channel 将序列化好的 JSON 发送给单写线程串行处理，
    /// 保证多次 save() 调用的写入顺序与调用顺序一致（FIFO），避免并发写入竞态。
    pub fn save(&self) {
        match serde_json::to_string_pretty(&self.config) {
            Ok(json) => {
                match self.save_sender.lock() {
                    Ok(sender_guard) => {
                        if let Some(sender) = sender_guard.as_ref() {
                            if let Err(e) = sender.send(json) {
                                log::warn!("发送配置保存任务失败（写线程已退出）: {}", e);
                            }
                        } else {
                            // sender 已被 take()，说明已 shutdown，丢弃请求
                            log::debug!("save() 在 shutdown 后被调用，已忽略");
                        }
                    }
                    Err(_) => {
                        log::error!("save_sender 锁中毒，无法保存配置");
                    }
                }
            }
            Err(e) => log::warn!("序列化配置失败: {}", e),
        }
    }

    /// 原子写入：先写到 .tmp 临时文件，再 rename 到目标路径
    /// 这样即使在写入过程中进程被杀，也不会产生半截损坏的配置文件
    pub fn atomic_write(path: &std::path::Path, content: &str) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(ConfigError::IoError)?;
        }

        let mut tmp_path = path.to_path_buf();
        tmp_path.set_extension("json.tmp");
        fs::write(&tmp_path, content).map_err(ConfigError::IoError)?;
        fs::rename(&tmp_path, path).map_err(ConfigError::IoError)?;
        Ok(())
    }

    /// 保存配置到文件（返回错误，用于命令函数）
    /// 注意：此方法在调用线程同步执行 I/O，仅用于需要立即知道结果的场景
    #[allow(dead_code)]
    pub fn save_with_result(&self) -> Result<(), ConfigError> {
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)
                .map_err(ConfigError::IoError)?;
        }

        let json = serde_json::to_string_pretty(&self.config)
            .map_err(ConfigError::SerializationError)?;

        Self::atomic_write(&self.config_path, &json)
    }

    pub fn get_config_path(&self) -> String {
        self.config_path.to_string_lossy().to_string()
    }

    /// 切换配置文件路径
    ///
    /// 语义为"将当前配置移动到新路径"：
    /// 1. 将 config_path 切换到新路径
    /// 2. 调用 save() 将当前内存中的配置写入新路径
    ///
    /// 这样保证新路径拥有完整配置，旧路径文件保持不变。
    /// 不再从新路径 load_config，避免新路径不存在时丢失内存中已有的配置数据。
    pub fn change_config_path(&mut self, new_path: String) -> bool {
        let new_path_buf = PathBuf::from(new_path);

        if let Some(parent) = new_path_buf.parent() {
            let _ = fs::create_dir_all(parent);
        }

        // 切换 config_path 到新路径
        self.config_path = new_path_buf.clone();
        // 同步更新写线程共享的路径，避免写线程仍写旧路径
        if let Ok(mut guard) = self.write_path.lock() {
            *guard = new_path_buf;
        } else {
            log::error!("write_path 锁中毒，无法更新配置路径");
        }
        // 将当前内存中的配置写入新路径（保证新路径有完整配置）
        // 旧路径文件保持不变
        self.save();

        true
    }

    /// 优雅关闭后台保存线程
    ///
    /// 1. take() 出 save_sender 中的 Sender 并 drop，触发写线程退出 `for json in save_rx` 循环；
    /// 2. take() 出 save_handle 中的 JoinHandle 并 join，等待线程处理完所有 pending 任务后退出。
    ///
    /// 调用此方法后再次调用 `save()` 会被静默忽略（不会 panic）。
    /// 应用退出前应调用此方法以避免 pending 数据丢失。
    ///
    /// 注意：ConfigManager 通常通过 Tauri State 管理，生命周期与应用一致，
    /// 因此未在 Drop 中实现，而是提供显式 shutdown 方法供应用退出逻辑调用。
    pub fn shutdown(&self) {
        // 1. drop sender，让写线程退出循环
        if let Ok(mut sender_guard) = self.save_sender.lock() {
            sender_guard.take();
        } else {
            log::error!("save_sender 锁中毒，无法优雅关闭写线程");
        }
        // 2. join 线程，等待 pending 任务处理完毕
        if let Ok(mut handle_guard) = self.save_handle.lock() {
            if let Some(handle) = handle_guard.take() {
                let _ = handle.join();
            }
        } else {
            log::error!("save_handle 锁中毒，无法 join 写线程");
        }
    }

    fn ensure_local_user(&mut self) {
        let local_exists = self.config.users.iter().any(|u| u.user_id == LOCAL_USER_ID);

        if !local_exists {
            self.config.users.insert(0, UserData::new_local());
            self.save();
        }

        if self.config.current_user_id.is_none() {
            self.config.current_user_id = Some(LOCAL_USER_ID.to_string());
            self.save();
        }
    }

    fn get_current_user_data(&self) -> Option<&UserData> {
        self.config.current_user_id.as_ref().and_then(|user_id| {
            self.config.users.iter().find(|u| u.user_id == *user_id)
        })
    }

    pub fn get_current_user_data_mut(&mut self) -> Option<&mut UserData> {
        self.config.current_user_id.as_ref().and_then(|user_id| {
            self.config.users.iter_mut().find(|u| u.user_id == *user_id)
        })
    }

    fn init_default_phrases(&mut self) {
        if let Some(user_data) = self.get_current_user_data_mut() {
            if user_data.phrases.is_empty() {
                let default_phrases = [
                    ("示例短语", "这是一个示例短语内容"),
                    ("当前时间", "{{datetime}}"),
                    ("当前日期", "{{date}}"),
                ];

                for (i, (name, content)) in default_phrases.iter().enumerate() {
                    let mut phrase = PhraseItem::new(name.to_string(), content.to_string());
                    phrase.order = (i + 1) as i32;
                    user_data.phrases.push(phrase);
                }
                self.save();
            }
        }
    }

    fn ensure_content_format(&mut self) {
        if let Some(user_data) = self.get_current_user_data_mut() {
            let mut needs_update = false;

            for phrase in &mut user_data.phrases {
                // 确保 content 不为空
                if phrase.content.is_empty() {
                    phrase.content = vec![ContentItem::default()];
                    needs_update = true;
                }

                // 迁移 category_id 到 category_ids
                // 如果 category_id 非空且 category_ids 为空，则进行迁移
                if !phrase.category_id.is_empty() && phrase.category_ids.is_empty() {
                    phrase.category_ids = vec![phrase.category_id.clone()];
                    needs_update = true;
                }
            }

            if needs_update {
                self.save();
            }
        }
    }

    fn ensure_phrase_orders(&mut self) {
        if let Some(user_data) = self.get_current_user_data_mut() {
            let mut needs_update = false;

            // 先按 order 字段稳定排序，保留用户自定义的相对顺序，
            // 避免在导入后用 Vec 顺序覆盖已有 order（如云端数据 Vec 顺序与 order 不一致时）。
            user_data.phrases.sort_by_key(|p| p.order);

            // Check for invalid order values (<= 0)
            let has_invalid = user_data.phrases.iter().any(|p| p.order <= 0);

            // Check for duplicate order values
            let mut orders: Vec<i32> = user_data.phrases.iter().map(|p| p.order).collect();
            orders.sort();
            let has_duplicates = orders.windows(2).any(|w| w[0] == w[1]);

            // Check for non-consecutive order values
            let has_gaps = if !orders.is_empty() {
                let expected: Vec<i32> = (1..=orders.len() as i32).collect();
                orders != expected
            } else {
                false
            };

            if has_invalid || has_duplicates || has_gaps {
                // Reassign consecutive incrementing order values
                // 此时 Vec 已按 order 排序，重排会保留用户的相对顺序
                for (i, phrase) in user_data.phrases.iter_mut().enumerate() {
                    phrase.order = (i + 1) as i32;
                }
                needs_update = true;
            }

            if needs_update {
                self.save();
            }
        }
    }

    /// 检查并修正快捷键配置
    /// 将旧版本的 "shift+alt" 自动修正为 "ctrl+alt+z"
    /// 将旧版本的 "alt+shift+z" 自动迁移为 "ctrl+alt+z"
    fn ensure_hotkey_fix(&mut self) {
        if let Some(user_data) = self.get_current_user_data_mut() {
            // 使用 normalize_hotkey 进行顺序无关的比较
            let normalized = normalize_hotkey(&user_data.hotkey);

            // 检查是否为旧版本的快捷键 "shift+alt"（不区分顺序）
            // normalize_hotkey 会把 "shift+alt"/"alt+shift" 归一化为 "alt+shift"
            let is_old_hotkey = normalized == "alt+shift";

            // 检查是否为旧版本的快捷键 "alt+shift+z"（不区分顺序）
            let is_old_hotkey_z = normalized == normalize_hotkey("alt+shift+z");

            if is_old_hotkey || is_old_hotkey_z {
                user_data.hotkey = "ctrl+alt+z".to_string();
                // 同时更新 hotkeys 中的旧快捷键
                let target = normalize_hotkey("alt+shift+z");
                for hk in &mut user_data.hotkeys {
                    if hk.hotkey_type == HotkeyType::Keyboard
                        && normalize_hotkey(&hk.key) == target
                    {
                        hk.key = "ctrl+alt+z".to_string();
                    }
                }
                self.save();
            }
        }
    }

    /// 确保多快捷键配置已初始化
    /// 如果 hotkeys 字段为空，则从旧的 hotkey 字段迁移
    fn ensure_hotkeys(&mut self) {
        if let Some(user_data) = self.get_current_user_data_mut() {
            // 如果 hotkeys 为空，从旧的 hotkey 字段迁移
            if user_data.hotkeys.is_empty() {
                user_data.hotkeys = vec![
                    HotkeyConfig::keyboard(user_data.hotkey.clone(), Some("默认快捷键".to_string())),
                    HotkeyConfig::mouse_middle(),
                ];
                self.save();
            } else {
                // 确保 hotkey 字段与 hotkeys 中的第一个键盘快捷键保持同步
                let first_keyboard_hotkey = user_data.hotkeys
                    .iter()
                    .find(|h| h.hotkey_type == HotkeyType::Keyboard && h.enabled);

                if let Some(keyboard_hotkey) = first_keyboard_hotkey {
                    if user_data.hotkey != keyboard_hotkey.key {
                        user_data.hotkey = keyboard_hotkey.key.clone();
                        self.save();
                    }
                }
            }
        }
    }



    pub fn add_phrase(&mut self, name: String, content: Vec<ContentItem>, category_id: Option<String>, hidden: Option<bool>, phrase_type: Option<String>, category_ids: Option<Vec<String>>, default_output_index: Option<i32>, after_execute_phrase_id: Option<String>, after_execute_delay: Option<u64>, shortcut: Option<String>, is_basic_mode: Option<bool>) -> Result<PhraseItem, ValidationError> {
        if name.len() > 1000 {
            return Err(ValidationError::NameTooLong);
        }

        if content.is_empty() {
            return Err(ValidationError::ContentEmpty);
        }
        if content.iter().any(|item| item.text.len() > 100000) {
            return Err(ValidationError::ContentTooLong);
        }

        let user_data = match self.get_current_user_data_mut() {
            Some(u) => u,
            None => {
                // 没有当前用户数据时，尝试确保本地用户存在后重试
                self.ensure_local_user();
                match self.get_current_user_data_mut() {
                    Some(u) => u,
                    None => {
                        log::error!("add_phrase: 无法获取当前用户数据，确保本地用户后仍然失败");
                        return Err(ValidationError::UserDataUnavailable);
                    }
                }
            }
        };

        let max_order = user_data.phrases.iter().map(|p| p.order).max().unwrap_or(0);

        let mut phrase = PhraseItem {
            id: Uuid::new_v4().to_string(),
            name,
            content,
            category_id: String::new(),
            category_ids: Vec::new(),
            default_output_index: None,
            hidden: false,
            r#type: "text".to_string(),
            order: max_order + 1,
            after_execute_phrase_id: None,
            after_execute_delay: None,
            shortcut: None,
            is_basic_mode: Some(true),
        };

        // 处理 category_id（向后兼容）
        if let Some(cid) = category_id {
            if !cid.is_empty() {
                phrase.category_id = cid.clone();
                // 如果 category_ids 为空，将 category_id 添加到 category_ids
                if phrase.category_ids.is_empty() {
                    phrase.category_ids.push(cid);
                }
            }
        }

        // 处理 category_ids（新字段优先）
        if let Some(cids) = category_ids {
            if !cids.is_empty() {
                phrase.category_ids = cids;
                // 同步更新 category_id 为第一个分类（向后兼容）
                if let Some(first_cid) = phrase.category_ids.first() {
                    phrase.category_id = first_cid.clone();
                }
            }
        }

        if let Some(h) = hidden {
            phrase.hidden = h;
        }
        if let Some(t) = phrase_type {
            phrase.r#type = t;
        }
        if let Some(doi) = default_output_index {
            phrase.default_output_index = (doi >= 0).then_some(doi);
        }
        if let Some(aepi) = after_execute_phrase_id {
            phrase.after_execute_phrase_id = (!aepi.is_empty()).then_some(aepi);
        }
        if let Some(aed) = after_execute_delay {
            phrase.after_execute_delay = Some(aed);
        }
        if let Some(s) = shortcut {
            phrase.shortcut = (!s.is_empty()).then_some(s);
        }
        if let Some(ibm) = is_basic_mode {
            phrase.is_basic_mode = Some(ibm);
        }

        user_data.phrases.push(phrase.clone());
        self.save();

        Ok(phrase)
    }

    pub fn update_phrase(&mut self, phrase_id: String, name: Option<String>, content: Option<Vec<ContentItem>>, category_id: Option<String>, hidden: Option<bool>, phrase_type: Option<String>, category_ids: Option<Vec<String>>, default_output_index: Option<i32>, after_execute_phrase_id: Option<String>, after_execute_delay: Option<u64>, shortcut: Option<String>, is_basic_mode: Option<bool>) -> Result<bool, ValidationError> {
        if phrase_id.is_empty() {
            return Err(ValidationError::EmptyId);
        }

        if let Some(ref n) = name {
            if n.len() > 1000 {
                return Err(ValidationError::NameTooLong);
            }
        }

        // 验证 content
        if let Some(ref c) = content {
            if c.is_empty() {
                return Err(ValidationError::ContentEmpty);
            }
            if c.iter().any(|item| item.text.len() > 100000) {
                return Err(ValidationError::ContentTooLong);
            }
        }

        let user_data = match self.get_current_user_data_mut() {
            Some(u) => u,
            None => {
                self.ensure_local_user();
                match self.get_current_user_data_mut() {
                    Some(u) => u,
                    None => {
                        log::error!("update_phrase: 无法获取当前用户数据");
                        return Err(ValidationError::UserDataUnavailable);
                    }
                }
            }
        };

        for phrase in &mut user_data.phrases {
            if phrase.id == phrase_id {
                if let Some(n) = name {
                    phrase.name = n;
                }
                if let Some(c) = content {
                    phrase.content = c;
                }
                if let Some(cid) = category_id {
                    phrase.category_id = cid;
                }
                if let Some(cids) = category_ids {
                    phrase.category_ids = cids;
                }
                if let Some(h) = hidden {
                    phrase.hidden = h;
                }
                if let Some(t) = phrase_type {
                    phrase.r#type = t;
                }
                if let Some(doi) = default_output_index {
                    phrase.default_output_index = (doi >= 0).then_some(doi);
                }
                if let Some(aepi) = after_execute_phrase_id {
                    phrase.after_execute_phrase_id = (!aepi.is_empty()).then_some(aepi);
                }
                if let Some(aed) = after_execute_delay {
                    phrase.after_execute_delay = Some(aed);
                }
                if let Some(s) = shortcut {
                    phrase.shortcut = (!s.is_empty()).then_some(s);
                }
                if let Some(ibm) = is_basic_mode {
                    phrase.is_basic_mode = Some(ibm);
                }
                self.save();
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn delete_phrase(&mut self, phrase_id: &str) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else {
            return false;
        };

        if let Some(pos) = user_data.phrases.iter().position(|p| p.id == phrase_id) {
            user_data.phrases.remove(pos);
            self.save();
            return true;
        }
        false
    }

    pub fn restore_phrase(&mut self, phrase: PhraseItem) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else { return false; };
        if user_data.phrases.iter().any(|item| item.id == phrase.id) { return false; }
        user_data.phrases.push(phrase);
        self.save();
        true
    }

    pub fn add_category(&mut self, name: String) -> Option<crate::config::models::Category> {
        let user_data = self.get_current_user_data_mut()?;

        let max_order = user_data.categories.iter().map(|c| c.order).max().unwrap_or(0);
        let mut category = crate::config::models::Category::new(name);
        category.order = max_order + 1;
        user_data.categories.push(category.clone());
        self.save();

        Some(category)
    }

    pub fn reorder_phrases(&mut self, phrase_ids: Vec<String>) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else {
            return false;
        };

        // 先构建 id -> 位置索引，避免对每个 id 都做 O(n) 的 find
        let mut index: HashMap<String, usize> = HashMap::new();
        for (i, phrase) in user_data.phrases.iter().enumerate() {
            index.insert(phrase.id.clone(), i);
        }

        for (i, phrase_id) in phrase_ids.iter().enumerate() {
            if let Some(&pos) = index.get(phrase_id) {
                user_data.phrases[pos].order = (i + 1) as i32;
            }
        }

        self.save();
        true
    }

    pub fn reorder_categories(&mut self, category_ids: Vec<String>) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else {
            return false;
        };

        // 先构建 id -> 位置索引，避免对每个 id 都做 O(n) 的 find
        let mut index: HashMap<String, usize> = HashMap::new();
        for (i, category) in user_data.categories.iter().enumerate() {
            index.insert(category.id.clone(), i);
        }

        for (i, category_id) in category_ids.iter().enumerate() {
            if let Some(&pos) = index.get(category_id) {
                user_data.categories[pos].order = (i + 1) as i32;
            }
        }

        self.save();
        true
    }

    pub fn get_phrases(&self) -> Vec<PhraseItem> {
        let mut phrases = self.get_current_user_data()
            .map(|u| u.phrases.clone())
            .unwrap_or_default();
        phrases.sort_by_key(|p| p.order);
        phrases
    }

    pub fn get_categories(&self) -> Vec<crate::config::models::Category> {
        let mut categories = self.get_current_user_data()
            .map(|u| u.categories.clone())
            .unwrap_or_default();
        categories.sort_by_key(|c| c.order);
        categories
    }

    pub fn replace_user_content(&mut self, categories: Vec<crate::config::models::Category>, phrases: Vec<PhraseItem>) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else { return false; };
        user_data.categories = categories;
        user_data.phrases = phrases;
        self.save();
        true
    }

    pub fn delete_category(&mut self, category_id: &str) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else {
            return false;
        };

        if let Some(pos) = user_data.categories.iter().position(|c| c.id == category_id) {
            user_data.categories.remove(pos);
            for phrase in &mut user_data.phrases {
                // 清理旧的 category_id 字段
                if phrase.category_id == category_id {
                    phrase.category_id.clear();
                }
                // 清理新的 category_ids 字段中的对应分类
                phrase.category_ids.retain(|id| id != category_id);
                // 同步 category_id 为 category_ids 的第一个元素
                phrase.category_id = phrase.category_ids.first().cloned().unwrap_or_default();
            }
            self.save();
            return true;
        }
        false
    }

    pub fn restore_category(&mut self, category: crate::config::models::Category, phrase_ids: Vec<String>) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else { return false; };
        if user_data.categories.iter().any(|item| item.id == category.id) { return false; }
        let category_id = category.id.clone();
        user_data.categories.push(category);
        for phrase in &mut user_data.phrases {
            if phrase_ids.contains(&phrase.id) && !phrase.category_ids.contains(&category_id) {
                phrase.category_ids.push(category_id.clone());
                phrase.category_id = phrase.category_ids.first().cloned().unwrap_or_default();
            }
        }
        self.save();
        true
    }

    pub fn update_category(&mut self, category_id: String, name: String) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else {
            return false;
        };

        for category in &mut user_data.categories {
            if category.id == category_id {
                category.name = name;
                self.save();
                return true;
            }
        }
        false
    }

    pub fn get_settings(&self) -> Option<UserData> {
        self.get_current_user_data().cloned()
    }

    pub fn update_settings(&mut self, theme_name: Option<String>, keep_window_open: Option<bool>, language: Option<String>, password_length: Option<i32>, password_uppercase: Option<bool>, password_lowercase: Option<bool>, password_digits: Option<bool>, password_symbols: Option<bool>, password_exclude_chars: Option<String>, hotkey: Option<String>, use_clipboard_output: Option<bool>, window_opacity: Option<f64>, backup_path: Option<String>, data_path: Option<String>, daily_quote: Option<String>) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else {
            return false;
        };

        if let Some(theme) = theme_name {
            user_data.theme_name = theme;
        }
        if let Some(keep_open) = keep_window_open {
            user_data.keep_window_open = keep_open;
        }
        if let Some(quote) = daily_quote {
            user_data.daily_quote = quote;
        }
        if let Some(lang) = language {
            user_data.language = lang;
        }
        if let Some(len) = password_length {
            user_data.password_length = len;
        }
        if let Some(uppercase) = password_uppercase {
            user_data.password_uppercase = uppercase;
        }
        if let Some(lowercase) = password_lowercase {
            user_data.password_lowercase = lowercase;
        }
        if let Some(digits) = password_digits {
            user_data.password_digits = digits;
        }
        if let Some(symbols) = password_symbols {
            user_data.password_symbols = symbols;
        }
        if let Some(exclude_chars) = password_exclude_chars {
            user_data.password_exclude_chars = exclude_chars;
        }
        if let Some(hk) = hotkey {
            user_data.hotkey = hk;
        }
        if let Some(use_cb) = use_clipboard_output {
            user_data.use_clipboard_output = use_cb;
        }
        if let Some(opacity) = window_opacity {
            user_data.window_opacity = opacity.clamp(0.3, 1.0);
        }
        if let Some(bp) = backup_path {
            user_data.backup_path = bp;
        }
        if let Some(dp) = data_path {
            user_data.data_path = dp;
        }

        self.save();
        true
    }

    /// 获取所有快捷键配置
    pub fn get_hotkeys(&self) -> Vec<HotkeyConfig> {
        self.get_current_user_data()
            .map(|u| u.hotkeys.clone())
            .unwrap_or_default()
    }

    /// 判断给定的已标准化快捷键字符串是否匹配任意启用的键盘主快捷键
    /// 仅返回是否匹配，避免 clone 整个 hotkeys Vec
    pub fn matches_keyboard_hotkey(&self, normalized_shortcut: &str) -> bool {
        let Some(user_data) = self.get_current_user_data() else {
            return false;
        };
        user_data.hotkeys.iter().any(|h| {
            h.enabled
                && h.hotkey_type == HotkeyType::Keyboard
                && normalize_hotkey(&h.key) == normalized_shortcut
        })
    }

    /// 通过已标准化的快捷键字符串查找对应的短语
    /// 仅 clone 匹配到的那一个短语，避免全量 clone
    pub fn find_phrase_by_shortcut(&self, normalized_shortcut: &str) -> Option<PhraseItem> {
        let user_data = self.get_current_user_data()?;
        user_data.phrases.iter().find_map(|p| {
            p.shortcut.as_ref().and_then(|s| {
                if normalize_hotkey(s) == normalized_shortcut {
                    Some(p.clone())
                } else {
                    None
                }
            })
        })
    }

    /// 更新快捷键配置
    pub fn update_hotkeys(&mut self, hotkeys: Vec<HotkeyConfig>) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else {
            return false;
        };

        // 对键盘快捷键的键字符串进行标准化处理
        let mut normalized_hotkeys = Vec::new();
        for mut hotkey in hotkeys {
            if hotkey.hotkey_type == HotkeyType::Keyboard {
                hotkey.key = normalize_hotkey(&hotkey.key);
            }
            normalized_hotkeys.push(hotkey);
        }

        user_data.hotkeys = normalized_hotkeys.clone();

        // 同步更新旧的 hotkey 字段（向后兼容）
        let first_keyboard_hotkey = normalized_hotkeys
            .iter()
            .find(|h| h.hotkey_type == HotkeyType::Keyboard && h.enabled);

        if let Some(keyboard_hotkey) = first_keyboard_hotkey {
            user_data.hotkey = keyboard_hotkey.key.clone();
        }

        self.save();
        true
    }

    /// 添加自定义快捷键
    pub fn add_hotkey(&mut self, mut hotkey_config: HotkeyConfig) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else {
            return false;
        };

        // 对键盘快捷键的键字符串进行标准化处理
        if hotkey_config.hotkey_type == HotkeyType::Keyboard {
            hotkey_config.key = normalize_hotkey(&hotkey_config.key);
        }

        user_data.hotkeys.push(hotkey_config);
        self.save();
        true
    }

    /// 删除快捷键
    pub fn delete_hotkey(&mut self, hotkey_id: &str) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else {
            return false;
        };

        let initial_len = user_data.hotkeys.len();
        user_data.hotkeys.retain(|h| h.id != hotkey_id);

        if user_data.hotkeys.len() < initial_len {
            // 同步更新旧的 hotkey 字段
            let first_keyboard_hotkey = user_data.hotkeys
                .iter()
                .find(|h| h.hotkey_type == HotkeyType::Keyboard && h.enabled);

            if let Some(keyboard_hotkey) = first_keyboard_hotkey {
                user_data.hotkey = keyboard_hotkey.key.clone();
            }

            self.save();
            true
        } else {
            false
        }
    }

    /// 更新快捷键启用状态
    pub fn toggle_hotkey(&mut self, hotkey_id: &str, enabled: bool) -> bool {
        let Some(user_data) = self.get_current_user_data_mut() else {
            return false;
        };

        for hotkey in &mut user_data.hotkeys {
            if hotkey.id == hotkey_id {
                hotkey.enabled = enabled;

                // 同步更新旧的 hotkey 字段
                if hotkey.hotkey_type == HotkeyType::Keyboard {
                    let first_enabled_keyboard = user_data.hotkeys
                        .iter()
                        .find(|h| h.hotkey_type == HotkeyType::Keyboard && h.enabled);

                    if let Some(keyboard_hotkey) = first_enabled_keyboard {
                        user_data.hotkey = keyboard_hotkey.key.clone();
                    }
                }

                self.save();
                return true;
            }
        }
        false
    }

    /// 获取默认分类ID
    pub fn get_default_category(&self) -> String {
        self.get_current_user_data()
            .map(|u| u.default_category_id.clone())
            .unwrap_or_default()
    }

    /// 设置默认分类ID
    pub fn set_default_category(&mut self, category_id: String) -> bool {
        let user_data = match self.get_current_user_data_mut() {
            Some(u) => u,
            None => return false,
        };

        user_data.default_category_id = category_id;
        self.save();
        true
    }
}
