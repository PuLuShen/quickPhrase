use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

pub const V1_0_1: &str = "1.0.1";
pub const V2_0_0: &str = "2.0.0";
pub const CURRENT_VERSION: &str = V2_0_0;

/// 迁移统计信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MigrationStats {
    /// 短语数量
    pub phrase_count: usize,
    /// 分类数量
    pub category_count: usize,
    /// 用户数量
    pub user_count: usize,
}

/// 迁移结果
#[derive(Debug, Clone)]
pub struct MigrationResult {
    /// 是否成功
    pub success: bool,
    /// 迁移路径（版本列表）
    pub migration_path: Vec<String>,
    /// 每个版本的统计信息
    pub version_stats: HashMap<String, MigrationStats>,
    /// 总耗时（毫秒）
    pub total_duration_ms: u64,
    /// 错误信息
    pub error_message: Option<String>,
}

/// 迁移上下文
pub struct MigrationContext {
    pub backup_path: Option<PathBuf>,
    pub version_stats: HashMap<String, MigrationStats>,
    pub start_time: Instant,
}

impl MigrationContext {
    pub fn new() -> Self {
        Self {
            backup_path: None,
            version_stats: HashMap::new(),
            start_time: Instant::now(),
        }
    }

    pub fn get_duration_ms(&self) -> u64 {
        self.start_time.elapsed().as_millis() as u64
    }
}

/// 版本迁移 trait
pub trait VersionMigration: Send + Sync {
    fn from_version(&self) -> &str;
    fn to_version(&self) -> &str;
    fn migrate(&self, config: serde_json::Value, context: &mut MigrationContext) -> Result<serde_json::Value, String>;
}

/// 迁移函数类型
type MigrationFn = Box<dyn VersionMigration>;

/// 迁移注册表
pub struct MigrationRegistry {
    migrations: HashMap<String, HashMap<String, MigrationFn>>,
}

impl MigrationRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            migrations: HashMap::new(),
        };
        registry.register_builtin_migrations();
        registry
    }

    fn register_builtin_migrations(&mut self) {
        self.register(Box::new(V1ToV2Migration));
    }

    /// 注册迁移函数
    pub fn register(&mut self, migration: MigrationFn) {
        let from = migration.from_version().to_string();
        let to = migration.to_version().to_string();
        
        self.migrations
            .entry(from)
            .or_default()
            .insert(to, migration);
    }

    /// 获取迁移路径（从源版本到目标版本）
    pub fn get_migration_path(&self, from_version: &str, to_version: &str) -> Option<Vec<String>> {
        if from_version == to_version {
            return Some(vec![]);
        }

        // 简单的线性迁移路径（适用于顺序版本）
        let mut path = Vec::new();
        let mut current = from_version.to_string();
        
        while current != to_version {
            let next_version = self.get_next_version(&current)?;
            path.push(next_version.clone());
            current = next_version;
        }

        Some(path)
    }

    /// 获取下一个版本
    fn get_next_version(&self, current_version: &str) -> Option<String> {
        if let Some(transitions) = self.migrations.get(current_version) {
            // 返回第一个可用的目标版本
            transitions.keys().next().cloned()
        } else {
            None
        }
    }

    /// 执行迁移
    pub fn execute_migration(
        &self,
        from_version: &str,
        to_version: &str,
        config: serde_json::Value,
        context: &mut MigrationContext,
    ) -> Result<serde_json::Value, String> {
        if let Some(transitions) = self.migrations.get(from_version) {
            if let Some(migration) = transitions.get(to_version) {
                return migration.migrate(config, context);
            }
        }
        Err(format!("未找到从 {} 到 {} 的迁移函数", from_version, to_version))
    }
}

impl Default for MigrationRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// V1 到 V2 迁移实现
struct V1ToV2Migration;

impl VersionMigration for V1ToV2Migration {
    fn from_version(&self) -> &str {
        V1_0_1
    }

    fn to_version(&self) -> &str {
        V2_0_0
    }

    fn migrate(&self, config: serde_json::Value, context: &mut MigrationContext) -> Result<serde_json::Value, String> {
        let legacy: LegacyConfig = serde_json::from_value(config)
            .map_err(|e| format!("解析旧版本配置失败: {}", e))?;

        let mut stats = MigrationStats::default();
        let mut migrated_users = Vec::new();

        for legacy_user in legacy.users {
            stats.user_count += 1;
            let mut migrated_phrases = Vec::new();

            for phrase in legacy_user.phrases {
                stats.phrase_count += 1;

                let content_items = vec![serde_json::json!({
                    "text": phrase.content,
                    "after_execute_phrase_id": null,
                    "after_execute_delay": 100
                })];

                let category_ids = if !phrase.category_id.is_empty() {
                    vec![phrase.category_id.clone()]
                } else {
                    Vec::new()
                };

                migrated_phrases.push(serde_json::json!({
                    "id": phrase.id,
                    "name": phrase.name,
                    "content": content_items,
                    "category_id": phrase.category_id,
                    "category_ids": category_ids,
                    "default_output_index": null,
                    "hidden": phrase.hidden,
                    "type": phrase.r#type,
                    "order": phrase.order,
                    "after_execute_phrase_id": null,
                    "after_execute_delay": null,
                    "shortcut": null,
                    "is_basic_mode": true
                }));
            }

            let mut migrated_categories = Vec::new();
            for (index, category) in legacy_user.categories.into_iter().enumerate() {
                stats.category_count += 1;
                migrated_categories.push(serde_json::json!({
                    "id": category.id,
                    "name": category.name,
                    "order": (index + 1) as i32
                }));
            }

            let global_hotkey = if legacy.hotkey.to_lowercase().replace(' ', "") == "alt+shift"
                || legacy.hotkey.to_lowercase().replace(' ', "") == "shift+alt"
            {
                "ctrl+alt+z".to_string()
            } else {
                legacy.hotkey.clone()
            };

            migrated_users.push(serde_json::json!({
                "user_id": legacy_user.user_id,
                "username": legacy_user.username,
                "email": legacy_user.email,
                "phrases": migrated_phrases,
                "categories": migrated_categories,
                "theme_name": legacy_user.theme_name,
                "keep_window_open": legacy_user.keep_window_open,
                "language": legacy_user.language,
                "password_length": legacy_user.password_length,
                "password_uppercase": legacy_user.password_uppercase,
                "password_lowercase": legacy_user.password_lowercase,
                "password_digits": legacy_user.password_digits,
                "password_symbols": legacy_user.password_symbols,
                "password_exclude_chars": "",
                "hotkey": global_hotkey,
                "use_clipboard_output": true,
                "auto_start": false,
                "window_opacity": 1.0
            }));
        }

        context.version_stats.insert(V2_0_0.to_string(), stats);

        Ok(serde_json::json!({
            "version": V2_0_0,
            "users": migrated_users,
            "current_user_id": legacy.current_user_id,
            "hotkey": legacy.hotkey,
            "config_path": legacy.config_path
        }))
    }
}

// 旧版本数据结构（保持向后兼容）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegacyPhraseItem {
    pub id: String,
    pub name: String,
    pub content: String,
    #[serde(default)]
    pub category_id: String,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default = "default_phrase_type")]
    pub r#type: String,
    #[serde(default)]
    pub order: i32,
}

fn default_phrase_type() -> String {
    "text".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegacyCategory {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegacyUserData {
    pub user_id: String,
    pub username: String,
    pub email: String,
    #[serde(default)]
    pub phrases: Vec<LegacyPhraseItem>,
    #[serde(default)]
    pub categories: Vec<LegacyCategory>,
    #[serde(default = "default_theme")]
    pub theme_name: String,
    #[serde(default)]
    pub keep_window_open: bool,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_password_length")]
    pub password_length: i32,
    #[serde(default = "default_true")]
    pub password_uppercase: bool,
    #[serde(default = "default_true")]
    pub password_lowercase: bool,
    #[serde(default = "default_true")]
    pub password_digits: bool,
    #[serde(default = "default_true")]
    pub password_symbols: bool,
}

fn default_theme() -> String {
    "dark".to_string()
}

fn default_language() -> String {
    "zh_CN".to_string()
}

fn default_password_length() -> i32 {
    16
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegacyConfig {
    #[serde(default)]
    pub users: Vec<LegacyUserData>,
    pub current_user_id: Option<String>,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    pub config_path: Option<String>,
}

fn default_hotkey() -> String {
    "ctrl+alt+z".to_string()
}

/// 备份管理器
pub struct BackupManager {
    /// 备份目录
    backup_dir: PathBuf,
}

impl BackupManager {
    /// 创建新的备份管理器
    pub fn new(config_path: &PathBuf) -> Self {
        let backup_dir = config_path
            .parent()
            .unwrap_or(&std::path::Path::new("."))
            .join("backups");

        Self { backup_dir }
    }

    /// 创建备份
    pub fn create_backup(&self, config_path: &PathBuf) -> Result<PathBuf, String> {
        // 确保备份目录存在
        fs::create_dir_all(&self.backup_dir)
            .map_err(|e| format!("创建备份目录失败: {}", e))?;

        // 生成备份文件名（包含时间戳）
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let backup_name = format!(
            "config_backup_{}.json",
            timestamp
        );
        let backup_path = self.backup_dir.join(backup_name);

        // 复制配置文件
        fs::copy(config_path, &backup_path)
            .map_err(|e| format!("创建备份失败: {}", e))?;

        log_migration_info(&format!("备份已创建: {}", backup_path.display()));

        Ok(backup_path)
    }

    /// 从备份恢复
    pub fn restore_from_backup(&self, backup_path: &PathBuf, config_path: &PathBuf) -> Result<(), String> {
        if !backup_path.exists() {
            return Err(format!("备份文件不存在: {}", backup_path.display()));
        }

        fs::copy(backup_path, config_path)
            .map_err(|e| format!("恢复备份失败: {}", e))?;

        log_migration_info(&format!("已从备份恢复: {}", backup_path.display()));

        Ok(())
    }

}

/// 日志记录函数
fn log_migration_info(message: &str) {
    log::info!("[Migration] message_length={}", message.chars().count());
}

/// 检测配置文件版本
///
/// 修复低优先级 #10：原实现先检查"短语 content 是否为字符串"（V1 特征），
/// 再检查 V2 特有字段。但 V2 的 content 字段也可能是字符串（如手动编辑），
/// 导致 V2 配置被误判为 V1。现改为先检查 V2 特有字段，再退回 V1 判断。
pub fn detect_version(config_path: &PathBuf) -> Option<String> {
    if !config_path.exists() {
        return None;
    }

    if let Ok(content) = fs::read_to_string(config_path) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
            // 检查显式的版本字段
            if let Some(version) = json.get("version").and_then(|v| v.as_str()) {
                return Some(version.to_string());
            }

            // 检测旧版本特征
            if json.get("users").is_some() {
                if let Some(users) = json.get("users").and_then(|u| u.as_array()) {
                    if let Some(first_user) = users.first() {
                        // 修复 #10：先检查 V2.0.0 特有字段，避免 V2 配置被
                        // content 字段类型误判为 V1。V2 引入了 use_clipboard_output /
                        // window_opacity / password_exclude_chars / after_execute_phrase_id
                        // 等新字段，且 V2 的 phrase content 是数组而非字符串。
                        if first_user.get("use_clipboard_output").is_some()
                            || first_user.get("window_opacity").is_some()
                            || first_user.get("password_exclude_chars").is_some()
                        {
                            return Some(V2_0_0.to_string());
                        }

                        // 检查短语 content 是否为字符串（V1 特征）
                        // V2 的 content 是对象数组 [{text, after_execute_phrase_id, ...}]
                        if let Some(phrases) = first_user.get("phrases").and_then(|p| p.as_array()) {
                            if let Some(first_phrase) = phrases.first() {
                                if let Some(content) = first_phrase.get("content") {
                                    if content.is_string() {
                                        return Some(V1_0_1.to_string());
                                    }
                                    // content 是数组 → V2 格式
                                    return Some(V2_0_0.to_string());
                                }
                            }
                        }
                    }
                }

                return Some(V1_0_1.to_string());
            }
        }
    }

    None
}

/// 执行链式迁移
pub fn execute_chain_migration(
    config_path: &PathBuf,
    registry: &MigrationRegistry,
) -> MigrationResult {
    let mut context = MigrationContext::new();

    // 检测当前版本
    let current_version = match detect_version(config_path) {
        Some(v) => v,
        None => {
            let duration_ms = context.get_duration_ms();
            return MigrationResult {
                success: false,
                migration_path: vec![],
                version_stats: HashMap::new(),
                total_duration_ms: duration_ms,
                error_message: Some("无法检测配置文件版本".to_string()),
            };
        }
    };

    // 检查是否需要迁移
    if current_version == CURRENT_VERSION {
        log_migration_info(&format!("配置文件已是最新版本 {}", CURRENT_VERSION));
        let duration_ms = context.get_duration_ms();
        return MigrationResult {
            success: true,
            migration_path: vec![],
            version_stats: HashMap::new(),
            total_duration_ms: duration_ms,
            error_message: None,
        };
    }

    // 获取迁移路径
    let migration_path = match registry.get_migration_path(&current_version, CURRENT_VERSION) {
        Some(path) => path,
        None => {
            let duration_ms = context.get_duration_ms();
            return MigrationResult {
                success: false,
                migration_path: vec![],
                version_stats: HashMap::new(),
                total_duration_ms: duration_ms,
                error_message: Some(format!(
                    "无法找到从 {} 到 {} 的迁移路径",
                    current_version, CURRENT_VERSION
                )),
            };
        }
    };

    if migration_path.is_empty() {
        let duration_ms = context.get_duration_ms();
        return MigrationResult {
            success: true,
            migration_path: vec![],
            version_stats: HashMap::new(),
            total_duration_ms: duration_ms,
            error_message: None,
        };
    }

    log_migration_info(&format!(
        "检测到版本 {}，开始迁移到 {}",
        current_version, CURRENT_VERSION
    ));
    log_migration_info(&format!(
        "迁移路径: {} -> {}",
        current_version,
        migration_path.join(" -> ")
    ));

    // 创建备份
    let backup_manager = BackupManager::new(config_path);
    let backup_path = match backup_manager.create_backup(config_path) {
        Ok(path) => {
            context.backup_path = Some(path.clone());
            Some(path)
        }
        Err(e) => {
            log_migration_info(&format!("警告: 创建备份失败: {}", e));
            None
        }
    };

    // 读取配置文件
    let config_content = match fs::read_to_string(config_path) {
        Ok(content) => content,
        Err(e) => {
            let duration_ms = context.get_duration_ms();
            return MigrationResult {
                success: false,
                migration_path,
                version_stats: context.version_stats,
                total_duration_ms: duration_ms,
                error_message: Some(format!("读取配置文件失败: {}", e)),
            };
        }
    };

    let mut config: serde_json::Value = match serde_json::from_str(&config_content) {
        Ok(c) => c,
        Err(e) => {
            let duration_ms = context.get_duration_ms();
            return MigrationResult {
                success: false,
                migration_path,
                version_stats: context.version_stats,
                total_duration_ms: duration_ms,
                error_message: Some(format!("解析配置文件失败: {}", e)),
            };
        }
    };

    // 执行链式迁移
    let mut current_version = current_version;
    for target_version in &migration_path {
        log_migration_info(&format!(
            "执行迁移: {} -> {}",
            current_version, target_version
        ));

        match registry.execute_migration(&current_version, target_version, config, &mut context) {
            Ok(migrated) => {
                config = migrated;
                log_migration_info(&format!("迁移完成: {} -> {}", current_version, target_version));
                current_version = target_version.clone();
            }
            Err(e) => {
                log_migration_info(&format!("迁移失败: {}", e));

                // 尝试恢复备份
                if let Some(ref backup) = backup_path {
                    log_migration_info("尝试从备份恢复...");
                    if let Err(restore_err) = backup_manager.restore_from_backup(backup, config_path) {
                        log_migration_info(&format!("恢复备份失败: {}", restore_err));
                    }
                }

                let duration_ms = context.get_duration_ms();
                return MigrationResult {
                    success: false,
                    migration_path,
                    version_stats: context.version_stats,
                    total_duration_ms: duration_ms,
                    error_message: Some(e),
                };
            }
        }
    }

    // 保存迁移后的配置（使用原子写入，避免进程被杀时产生半截损坏的配置文件）
    match serde_json::to_string_pretty(&config) {
        Ok(json_string) => {
            if let Err(e) = crate::config::ConfigManager::atomic_write(config_path, &json_string) {
                let duration_ms = context.get_duration_ms();
                return MigrationResult {
                    success: false,
                    migration_path,
                    version_stats: context.version_stats,
                    total_duration_ms: duration_ms,
                    error_message: Some(format!("保存配置文件失败: {}", e)),
                };
            }
        }
        Err(e) => {
            let duration_ms = context.get_duration_ms();
            return MigrationResult {
                success: false,
                migration_path,
                version_stats: context.version_stats,
                total_duration_ms: duration_ms,
                error_message: Some(format!("序列化配置失败: {}", e)),
            };
        }
    }

    // 记录迁移统计
    log_migration_stats(&context);

    let duration_ms = context.get_duration_ms();
    MigrationResult {
        success: true,
        migration_path,
        version_stats: context.version_stats,
        total_duration_ms: duration_ms,
        error_message: None,
    }
}

/// 记录迁移统计信息
fn log_migration_stats(context: &MigrationContext) {
    log_migration_info(&format!("迁移总耗时: {} ms", context.get_duration_ms()));

    for (version, stats) in &context.version_stats {
        log_migration_info(&format!(
            "版本 {} 统计: {} 个用户, {} 个短语, {} 个分类",
            version, stats.user_count, stats.phrase_count, stats.category_count
        ));
    }
}

/// 迁移配置文件（向后兼容的主入口）
pub fn migrate_config(config_path: &PathBuf) -> bool {
    let registry = MigrationRegistry::new();
    let result = execute_chain_migration(config_path, &registry);

    if !result.success {
        if let Some(error) = &result.error_message {
            log_migration_info(&format!("迁移失败: {}", error));
        }
        return false;
    }

    if !result.migration_path.is_empty() {
        log_migration_info(&format!(
            "迁移完成，配置文件已更新到版本 {}",
            CURRENT_VERSION
        ));
    }

    log_migration_info(&format!(
        "迁移检查完成，耗时 {} ms，记录了 {} 个版本的统计信息",
        result.total_duration_ms,
        result.version_stats.len()
    ));

    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// 为每个测试创建独立的临时文件路径，避免并发冲突。
    fn unique_test_path(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let n = SEQ.fetch_add(1, Ordering::SeqCst);
        let pid = std::process::id();
        let path = std::env::temp_dir()
            .join(format!("qp_migration_test_{}_{}_{}.json", pid, n, tag));
        // 如果已存在则先删除
        let _ = std::fs::remove_file(&path);
        path
    }

    fn write_config(content: &str, path: &PathBuf) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(path, content).expect("写入测试配置文件失败");
    }

    /// 不存在的文件应返回 None。
    #[test]
    fn test_detect_version_nonexistent_file_returns_none() {
        let path = unique_test_path("nonexistent");
        // 确保文件不存在
        let _ = std::fs::remove_file(&path);
        assert_eq!(detect_version(&path), None);
    }

    /// 显式 version 字段应直接返回该版本字符串。
    #[test]
    fn test_detect_version_explicit_version_field() {
        let path = unique_test_path("explicit");
        write_config(r#"{"version":"2.0.0","users":[]}"#, &path);
        assert_eq!(detect_version(&path), Some("2.0.0".to_string()));
    }

    /// 显式 version 字段可以是任意值（如未来版本）。
    #[test]
    fn test_detect_version_explicit_future_version() {
        let path = unique_test_path("future");
        write_config(r#"{"version":"9.9.9"}"#, &path);
        assert_eq!(detect_version(&path), Some("9.9.9".to_string()));
    }

    /// 无 version 字段但 use_clipboard_output 字段存在 → V2.0.0。
    #[test]
    fn test_detect_version_v2_by_use_clipboard_output_field() {
        let path = unique_test_path("v2_clipboard");
        write_config(
            r#"{"users":[{"user_id":"u1","use_clipboard_output":true}]}"#,
            &path,
        );
        assert_eq!(detect_version(&path), Some(V2_0_0.to_string()));
    }

    /// 无 version 字段但 window_opacity 字段存在 → V2.0.0。
    #[test]
    fn test_detect_version_v2_by_window_opacity_field() {
        let path = unique_test_path("v2_opacity");
        write_config(
            r#"{"users":[{"user_id":"u1","window_opacity":1.0}]}"#,
            &path,
        );
        assert_eq!(detect_version(&path), Some(V2_0_0.to_string()));
    }

    /// 无 version 字段但 password_exclude_chars 字段存在 → V2.0.0。
    #[test]
    fn test_detect_version_v2_by_password_exclude_chars_field() {
        let path = unique_test_path("v2_exclude");
        write_config(
            r#"{"users":[{"user_id":"u1","password_exclude_chars":""}]}"#,
            &path,
        );
        assert_eq!(detect_version(&path), Some(V2_0_0.to_string()));
    }

    /// phrases[].content 是字符串（V1 特征） → V1.0.1。
    #[test]
    fn test_detect_version_v1_by_string_content() {
        let path = unique_test_path("v1_string");
        write_config(
            r#"{"users":[{"user_id":"u1","phrases":[{"id":"p1","content":"hello"}]}]}"#,
            &path,
        );
        assert_eq!(detect_version(&path), Some(V1_0_1.to_string()));
    }

    /// phrases[].content 是数组（V2 特征） → V2.0.0。
    #[test]
    fn test_detect_version_v2_by_array_content() {
        let path = unique_test_path("v2_array");
        write_config(
            r#"{"users":[{"user_id":"u1","phrases":[{"id":"p1","content":[{"text":"hello"}]}]}]}"#,
            &path,
        );
        assert_eq!(detect_version(&path), Some(V2_0_0.to_string()));
    }

    /// V2 特有字段优先于 V1 content 字符串判断（修复 #10）。
    #[test]
    fn test_detect_version_v2_field_takes_precedence_over_v1_content() {
        // 该配置同时有 V2 字段和 V1 风格 content 字符串
        // 应被识别为 V2.0.0（修复点：先检查 V2 字段再检查 content 类型）
        let path = unique_test_path("v2_precedence");
        write_config(
            r#"{"users":[{"user_id":"u1","use_clipboard_output":true,"phrases":[{"id":"p1","content":"legacy_string"}]}]}"#,
            &path,
        );
        assert_eq!(
            detect_version(&path),
            Some(V2_0_0.to_string()),
            "V2 字段应优先于 V1 content 字符串特征"
        );
    }

    /// 有 users 但无 version、无 V2 特征字段、无 phrases → 默认 V1.0.1。
    #[test]
    fn test_detect_version_users_only_falls_back_to_v1() {
        let path = unique_test_path("users_only");
        write_config(r#"{"users":[]}"#, &path);
        assert_eq!(detect_version(&path), Some(V1_0_1.to_string()));
    }

    /// 有 users 且首用户无 V2 特征、无 phrases → 默认 V1.0.1。
    #[test]
    fn test_detect_version_user_without_phrases_falls_back_to_v1() {
        let path = unique_test_path("user_no_phrases");
        write_config(
            r#"{"users":[{"user_id":"u1"}]}"#,
            &path,
        );
        assert_eq!(detect_version(&path), Some(V1_0_1.to_string()));
    }

    /// 无效 JSON 应返回 None（不 panic）。
    #[test]
    fn test_detect_version_invalid_json_returns_none() {
        let path = unique_test_path("invalid");
        write_config(r#"not valid json"#, &path);
        assert_eq!(detect_version(&path), None);
    }

    /// 空 JSON 对象应返回 None。
    #[test]
    fn test_detect_version_empty_json_returns_none() {
        let path = unique_test_path("empty");
        write_config(r#"{}"#, &path);
        assert_eq!(detect_version(&path), None);
    }

    /// 空文件应返回 None。
    #[test]
    fn test_detect_version_empty_file_returns_none() {
        let path = unique_test_path("empty_file");
        write_config("", &path);
        assert_eq!(detect_version(&path), None);
    }

    /// users 不是数组时，仅检查到 users 字段存在 → V1.0.1。
    #[test]
    fn test_detect_version_users_not_array_falls_back_to_v1() {
        let path = unique_test_path("users_not_array");
        write_config(r#"{"users":"not_an_array"}"#, &path);
        // users 存在但非数组，走到 Some(V1_0_1) 分支
        assert_eq!(detect_version(&path), Some(V1_0_1.to_string()));
    }

    /// phrases 不是数组时，first_user 存在但无法解析 phrases → V1.0.1。
    #[test]
    fn test_detect_version_phrases_not_array() {
        let path = unique_test_path("phrases_not_array");
        write_config(
            r#"{"users":[{"user_id":"u1","phrases":"not_an_array"}]}"#,
            &path,
        );
        // users[0] 存在但无 V2 字段，phrases 非数组，最终落到 Some(V1_0_1)
        assert_eq!(detect_version(&path), Some(V1_0_1.to_string()));
    }

    // ========== MigrationRegistry 测试 ==========

    /// 新建 registry 应自动注册 V1→V2 迁移。
    #[test]
    fn test_migration_registry_default_includes_v1_to_v2() {
        let registry = MigrationRegistry::new();
        let path = registry.get_migration_path(V1_0_1, V2_0_0);
        assert!(path.is_some(), "应能找到 V1→V2 迁移路径");
        let path = path.unwrap();
        assert_eq!(path, vec![V2_0_0.to_string()]);
    }

    /// 相同版本的迁移路径应为空 vec。
    #[test]
    fn test_migration_registry_same_version_returns_empty_path() {
        let registry = MigrationRegistry::new();
        let path = registry.get_migration_path(V2_0_0, V2_0_0);
        assert_eq!(path, Some(vec![]));
    }

    /// 不存在的版本迁移路径应返回 None。
    #[test]
    fn test_migration_registry_unknown_version_returns_none() {
        let registry = MigrationRegistry::new();
        let path = registry.get_migration_path("0.0.1", V2_0_0);
        assert_eq!(path, None);
    }

    /// execute_migration 对不存在的迁移应返回错误。
    #[test]
    fn test_migration_registry_execute_unknown_returns_error() {
        let registry = MigrationRegistry::new();
        let mut ctx = MigrationContext::new();
        let result = registry.execute_migration(
            "0.0.1",
            "0.0.2",
            serde_json::json!({}),
            &mut ctx,
        );
        assert!(result.is_err(), "未注册的迁移应返回错误");
    }

    // ========== MigrationContext 测试 ==========

    #[test]
    fn test_migration_context_new_initializes_stats() {
        let ctx = MigrationContext::new();
        assert!(ctx.version_stats.is_empty());
        assert!(ctx.backup_path.is_none());
    }

    #[test]
    fn test_migration_context_get_duration_ms_positive_after_creation() {
        let ctx = MigrationContext::new();
        // 立即查询可能为 0（精度问题），但应不 panic
        let _ = ctx.get_duration_ms();
    }

    // ========== MigrationStats 默认值 ==========

    #[test]
    fn test_migration_stats_default_is_zero() {
        let stats = MigrationStats::default();
        assert_eq!(stats.phrase_count, 0);
        assert_eq!(stats.category_count, 0);
        assert_eq!(stats.user_count, 0);
    }

    // ========== 版本常量 ==========

    #[test]
    fn test_version_constants_match_expected() {
        assert_eq!(V1_0_1, "1.0.1");
        assert_eq!(V2_0_0, "2.0.0");
        assert_eq!(CURRENT_VERSION, V2_0_0);
    }
}
