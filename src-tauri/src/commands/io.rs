use tauri::State;
use crate::AppState;
use crate::config;
use crate::privacy::{json_value_type, redact_id};

/// 允许通过 read_text_file / write_text_file 处理的文件扩展名（小写）
fn is_allowed_text_extension(path: &str) -> bool {
    let ext = std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();
    matches!(ext.as_str(), "json" | "csv" | "txt")
}

/// 写入文本文件（导出 JSON/CSV 使用）。
/// 文件路径来自前端保存对话框（用户主动选择），仅允许 .json/.csv/.txt 扩展名。
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn write_text_file(path: String, content: String) -> Result<bool, String> {
    if !is_allowed_text_extension(&path) {
        log::warn!("write_text_file 拒绝非法扩展名: path_length={}", path.chars().count());
        return Err("不支持的文件类型".to_string());
    }
    // 限制写入内容大小，防止恶意超大内容
    if content.len() > 50 * 1024 * 1024 {
        return Err("写入内容过大（超过 50MB 限制）".to_string());
    }
    std::fs::write(&path, content)
        .map(|_| true)
        .map_err(|e| {
            log::error!("write_text_file 失败: {}", e);
            format!("写入文件失败: {}", e)
        })
}

/// 读取文本文件（导入 JSON/CSV 使用）。
/// 文件路径来自前端打开对话框（用户主动选择），仅允许 .json/.csv/.txt 扩展名，
/// 并限制文件大小防止读取超大文件。
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn read_text_file(path: String) -> Result<String, String> {
    if !is_allowed_text_extension(&path) {
        log::warn!("read_text_file 拒绝非法扩展名: path_length={}", path.chars().count());
        return Err("不支持的文件类型".to_string());
    }
    let meta = std::fs::metadata(&path)
        .map_err(|e| {
            log::error!("read_text_file 读取元数据失败: {}", e);
            format!("读取文件失败: {}", e)
        })?;
    if meta.len() > 20 * 1024 * 1024 {
        return Err("文件过大（超过 20MB 限制）".to_string());
    }
    std::fs::read_to_string(&path)
        .map_err(|e| {
            log::error!("read_text_file 失败: {}", e);
            format!("读取文件失败: {}", e)
        })
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn export_data(state: State<AppState>) -> Result<Option<String>, String> {
    let config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let user_data = match config_manager.get_settings() {
        Some(u) => u,
        None => {
            drop(config_manager);
            return Ok(None);
        }
    };

    let export_data = serde_json::json!({
        "phrases": user_data.phrases,
        "categories": user_data.categories,
        "exported_at": chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
    });

    drop(config_manager);
    let json = serde_json::to_string_pretty(&export_data)
        .map_err(|e| {
            log::error!("export_data 序列化失败: {}", e);
            e.to_string()
        })?;
    Ok(Some(json))
}

#[derive(serde::Serialize)]
pub(crate) struct ImportResult {
    /// 实际导入的短语数
    pub(crate) phrases_count: usize,
    /// 实际导入的分类数
    pub(crate) categories_count: usize,
    /// 解析失败被跳过的条目数
    pub(crate) skipped: usize,
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn import_data(app_handle: tauri::AppHandle, json_data: String, state: State<AppState>) -> Result<ImportResult, String> {
    // 校验输入非空
    let trimmed = json_data.trim();
    if trimmed.is_empty() {
        return Err("导入数据为空".to_string());
    }

    // 限制输入长度，防止恶意超大数据
    if trimmed.len() > 50 * 1024 * 1024 {
        return Err("导入数据过大（超过 50MB 限制）".to_string());
    }

    // 校验 JSON 顶层必须是对象
    let import_data: serde_json::Value = serde_json::from_str(trimmed)
        .map_err(|e| format!("JSON 解析失败: {}", e))?;
    if !import_data.is_object() {
        return Err("导入数据必须是 JSON 对象".to_string());
    }

    // 至少包含 phrases 或 categories 中的一个字段
    let has_phrases = import_data.get("phrases").is_some_and(|v| v.is_array());
    let has_categories = import_data.get("categories").is_some_and(|v| v.is_array());
    if !has_phrases && !has_categories {
        return Err("导入数据缺少 phrases 或 categories 字段".to_string());
    }

    // 步骤 1：在锁外解析所有 JSON 数据为 Vec<PhraseItem> / Vec<Category>
    // （解析过程中不持锁，避免上万条数据的反序列化阻塞其他命令）
    let mut new_phrases: Vec<config::PhraseItem> = Vec::new();
    let mut new_categories: Vec<config::Category> = Vec::new();
    let mut skipped = 0usize; // 空ID + 解析失败

    if let Some(phrases) = import_data.get("phrases").and_then(|p| p.as_array()) {
        // 限制单次导入条目数量
        if phrases.len() > 100000 {
            return Err(format!("短语数量过多（{} > 100000 上限）", phrases.len()));
        }
        let mut seen_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
        for phrase_value in phrases {
            match serde_json::from_value::<config::PhraseItem>(phrase_value.clone()) {
                Ok(phrase) => {
                    if phrase.id.is_empty() {
                        skipped += 1;
                        continue;
                    }
                    // 校验 name：不为空且长度不超过上限（与 add_phrase 一致）
                    if phrase.name.is_empty() || phrase.name.len() > 1000 {
                        log::warn!("跳过名称非法的短语条目: id={}, name_length={}", redact_id(&phrase.id), phrase.name.chars().count());
                        skipped += 1;
                        continue;
                    }
                    // 校验 content：每项 text 长度不超过上限（与 add_phrase 一致）
                    if phrase.content.iter().any(|item| item.text.len() > 100000) {
                        log::warn!("跳过内容过长的短语条目: id={}", redact_id(&phrase.id));
                        skipped += 1;
                        continue;
                    }
                    // 校验 phrase_type：非空时必须是合法枚举值
                    let type_str = phrase.r#type.trim();
                    if !type_str.is_empty() && config::PhraseType::from_str(type_str).is_none() {
                        log::warn!(
                            "跳过类型非法的短语条目: id={}, type=unknown, type_length={}",
                            redact_id(&phrase.id),
                            type_str.chars().count()
                        );
                        skipped += 1;
                        continue;
                    }
                    // 导入批内去重：同一 id 只保留第一条
                    if !seen_ids.insert(phrase.id.clone()) {
                        log::warn!("跳过导入数据内重复的短语条目: id={}", redact_id(&phrase.id));
                        skipped += 1;
                        continue;
                    }
                    new_phrases.push(phrase);
                }
                Err(_) => {
                    log::warn!(
                        "跳过解析失败的短语条目: value_type={}, serialized_length={}",
                        json_value_type(phrase_value),
                        phrase_value.to_string().chars().count()
                    );
                    skipped += 1;
                }
            }
        }
    }

    if let Some(categories) = import_data.get("categories").and_then(|c| c.as_array()) {
        if categories.len() > 10000 {
            return Err(format!("分类数量过多（{} > 10000 上限）", categories.len()));
        }
        for category_value in categories {
            match serde_json::from_value::<config::Category>(category_value.clone()) {
                Ok(category) => {
                    if category.id.is_empty() {
                        skipped += 1;
                        continue;
                    }
                    new_categories.push(category);
                }
                Err(_) => {
                    log::warn!(
                        "跳过解析失败的分类条目: value_type={}, serialized_length={}",
                        json_value_type(category_value),
                        category_value.to_string().chars().count()
                    );
                    skipped += 1;
                }
            }
        }
    }

    // 步骤 2：短锁获取已有数据的 ID 集合（构建 HashSet，O(n) 一次构建）
    let (existing_phrase_ids, existing_category_ids) = {
        let config_manager = state.config_manager.lock()
            .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
        let user_data = config_manager.get_settings()
            .ok_or_else(|| "无法获取当前用户数据".to_string())?;
        let existing_phrase_ids: std::collections::HashSet<String> =
            user_data.phrases.iter().map(|p| p.id.clone()).collect();
        let existing_category_ids: std::collections::HashSet<String> =
            user_data.categories.iter().map(|c| c.id.clone()).collect();
        (existing_phrase_ids, existing_category_ids)
    }; // 锁已释放

    // 步骤 3：锁外用 HashSet 做 O(1) 重复检测，过滤出待写入的新数据
    let mut phrases_count = 0usize;
    let mut categories_count = 0usize;

    let mut phrases_to_add: Vec<config::PhraseItem> = Vec::with_capacity(new_phrases.len());
    for phrase in new_phrases {
        if existing_phrase_ids.contains(&phrase.id) {
            skipped += 1;
        } else {
            phrases_to_add.push(phrase);
            phrases_count += 1;
        }
    }

    let mut categories_to_add: Vec<config::Category> = Vec::with_capacity(new_categories.len());
    for category in new_categories {
        if existing_category_ids.contains(&category.id) {
            skipped += 1;
        } else {
            categories_to_add.push(category);
            categories_count += 1;
        }
    }

    // 步骤 4：短锁一次性写入所有新数据
    if !phrases_to_add.is_empty() || !categories_to_add.is_empty() {
        let mut config_manager = state.config_manager.lock()
            .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
        let user_data = config_manager.get_current_user_data_mut()
            .ok_or_else(|| "无法获取当前用户数据".to_string())?;
        user_data.phrases.append(&mut phrases_to_add);
        user_data.categories.append(&mut categories_to_add);
        config_manager.save();
        drop(config_manager);
    }

    // 步骤 5：若有短语导入，刷新快捷键注册（导入的快捷键才能即时生效）
    if phrases_count > 0 {
        if let Err(e) = crate::refresh_all_hotkeys(&app_handle, &state) {
            log::warn!("import_data 刷新快捷键失败: {}", e);
        }
    }

    log::info!("import_data 完成: 导入 {} 个短语, {} 个分类, 跳过 {} 个",
        phrases_count, categories_count, skipped);

    Ok(ImportResult {
        phrases_count,
        categories_count,
        skipped,
    })
}
