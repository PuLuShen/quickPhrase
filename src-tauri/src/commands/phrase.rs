use tauri::State;
use crate::AppState;
use crate::config::{self, PhraseItem};
use crate::privacy::{content_text_length, json_value_type, redact_id, safe_phrase_type};

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_dynamic_variable_names() -> Vec<String> {
    crate::output::dynamic_variable_names()
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_phrases(state: State<AppState>) -> Result<Vec<PhraseItem>, String> {
    let config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("get_phrases 锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let phrases = config_manager.get_phrases();
    drop(config_manager);
    log::debug!("get_phrases 返回 {} 个短语", phrases.len());
    Ok(phrases)
}

/// 解析内容项数组：支持字符串或对象形式。
/// - 字符串：直接作为 text，无 afterExecute 配置
/// - 对象：读取 text/value、after_execute_phrase_id/afterExecutePhraseId、
///   after_execute_delay/afterExecuteDelay（支持 camelCase 与 snake_case 两种 key）
///
/// add_phrase 与 update_phrase 共用此函数，避免解析逻辑重复。
fn parse_content_items(values: Vec<serde_json::Value>) -> Result<Vec<config::ContentItem>, String> {
    use config::ContentItem;

    let result: Result<Vec<ContentItem>, serde_json::Error> = values.into_iter().map(|item| {
        if let Some(s) = item.as_str() {
            Ok(ContentItem {
                text: s.to_string(),
                after_execute_phrase_id: None,
                after_execute_delay: config::default_after_execute_delay(),
            })
        } else if item.is_object() {
            let text = item.get("text")
                .and_then(|v| v.as_str())
                .or_else(|| item.get("value").and_then(|v| v.as_str()))
                .unwrap_or("")
                .to_string();
            let after_execute_phrase_id = item.get("after_execute_phrase_id")
                .or_else(|| item.get("afterExecutePhraseId"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let after_execute_delay = item.get("after_execute_delay")
                .or_else(|| item.get("afterExecuteDelay"))
                .and_then(|v| v.as_u64())
                .unwrap_or_else(config::default_after_execute_delay);

            Ok(ContentItem {
                text,
                after_execute_phrase_id,
                after_execute_delay,
            })
        } else {
            log::warn!(
                "parse_content_items 遇到无法识别的内容项: value_type={}, serialized_length={}",
                json_value_type(&item),
                item.to_string().chars().count()
            );
            Ok(ContentItem::default())
        }
    }).collect();

    result.map_err(|e| {
        log::error!("parse_content_items 解析内容失败: {}", e);
        e.to_string()
    })
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn add_phrase(name: String, content: Vec<serde_json::Value>, category_id: Option<String>, hidden: Option<bool>, phrase_type: Option<String>, category_ids: Option<Vec<String>>, default_output_index: Option<i32>, after_execute_phrase_id: Option<String>, after_execute_delay: Option<u64>, shortcut: Option<String>, is_basic_mode: Option<bool>, state: State<AppState>) -> Result<Option<PhraseItem>, String> {
    log::info!(
        "add_phrase 调用: phrase_type={}, content_count={}, text_length={}, name_length={}, category_count={}, has_legacy_category={}, shortcut_length={}, hidden={:?}, is_basic_mode={:?}",
        safe_phrase_type(phrase_type.as_deref()),
        content.len(),
        content_text_length(&content),
        name.chars().count(),
        category_ids.as_ref().map_or(0, Vec::len),
        category_id.is_some(),
        shortcut.as_deref().map_or(0, |value| value.chars().count()),
        hidden,
        is_basic_mode
    );

    // 校验 phrase_type：非空时必须是合法枚举值（text/image/file/key/webpage/application）
    if let Some(ref pt) = phrase_type {
        if !pt.is_empty() && config::PhraseType::from_str(pt).is_none() {
            return Err(format!("未知的短语类型: {}", pt));
        }
    }

    let content_items = parse_content_items(content)?;
    log::info!("add_phrase 解析后内容项数量: {}", content_items.len());

    let mut config_manager = state.config_manager.lock()
        .map_err(|e| {
            log::error!("add_phrase 无法获取配置管理器锁: {}", e);
            "无法获取配置管理器锁".to_string()
        })?;
    let result = config_manager.add_phrase(name, content_items, category_id, hidden, phrase_type, category_ids, default_output_index, after_execute_phrase_id, after_execute_delay, shortcut, is_basic_mode)
        .map_err(|e| {
            log::error!("add_phrase ConfigManager添加失败: {}", e);
            e.to_string()
        })?;
    drop(config_manager);
    log::info!("add_phrase 成功: phrase_id={}", redact_id(&result.id));
    Ok(Some(result))
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn update_phrase(phrase_id: String, name: Option<String>, content: Option<Vec<serde_json::Value>>, category_id: Option<String>, hidden: Option<bool>, phrase_type: Option<String>, category_ids: Option<Vec<String>>, default_output_index: Option<i32>, after_execute_phrase_id: Option<String>, after_execute_delay: Option<u64>, shortcut: Option<String>, is_basic_mode: Option<bool>, state: State<AppState>) -> Result<bool, String> {
    let redacted_phrase_id = redact_id(&phrase_id);
    log::info!(
        "update_phrase 调用: phrase_id={}, phrase_type={}, content_count={}, text_length={}, name_length={}, category_count={}, has_legacy_category={}, shortcut_length={}",
        redacted_phrase_id,
        safe_phrase_type(phrase_type.as_deref()),
        content.as_ref().map_or(0, Vec::len),
        content.as_deref().map_or(0, content_text_length),
        name.as_deref().map_or(0, |value| value.chars().count()),
        category_ids.as_ref().map_or(0, Vec::len),
        category_id.is_some(),
        shortcut.as_deref().map_or(0, |value| value.chars().count())
    );
    // 校验 phrase_type：非空时必须是合法枚举值（text/image/file/key/webpage/application）
    if let Some(ref pt) = phrase_type {
        if !pt.is_empty() && config::PhraseType::from_str(pt).is_none() {
            return Err(format!("未知的短语类型: {}", pt));
        }
    }

    let content_items = content
        .map(parse_content_items)
        .transpose()?;

    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("update_phrase 锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let result = config_manager.update_phrase(phrase_id.clone(), name, content_items, category_id, hidden, phrase_type, category_ids, default_output_index, after_execute_phrase_id, after_execute_delay, shortcut, is_basic_mode)
        .map_err(|e| { log::error!("update_phrase 失败, phrase_id={}: {}", redacted_phrase_id, e); e.to_string() })?;
    drop(config_manager);
    log::info!("update_phrase 完成, phrase_id={}, result={}", redacted_phrase_id, result);
    Ok(result)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn delete_phrase(phrase_id: String, state: State<AppState>) -> Result<bool, String> {
    let redacted_phrase_id = redact_id(&phrase_id);
    log::info!("delete_phrase 调用: phrase_id={}", redacted_phrase_id);
    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("delete_phrase 锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let result = config_manager.delete_phrase(&phrase_id);
    drop(config_manager);
    log::info!("delete_phrase 完成: phrase_id={}, result={}", redacted_phrase_id, result);
    Ok(result)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn restore_phrase(phrase: PhraseItem, state: State<AppState>) -> Result<bool, String> {
    let mut manager = state.config_manager.lock().map_err(|_| "无法获取配置管理器锁".to_string())?;
    Ok(manager.restore_phrase(phrase))
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn output_phrase(content: String, phrase_type: Option<String>, use_clipboard: Option<bool>, state: State<AppState>) -> Result<(), String> {
    let p_type = phrase_type.clone().unwrap_or_else(|| "text".to_string());
    log::info!(
        "output_phrase 调用: type={}, use_clipboard={:?}, content_length={}",
        safe_phrase_type(Some(&p_type)),
        use_clipboard,
        content.chars().count()
    );

    // 修复 #26：拆分为两次短锁，避免 process（CPU 密集）+ output（含 sleep）长时间持锁
    // 短锁1：处理动态变量（无 sleep）
    let processed = {
        let mut text_output = state.text_output.lock()
            .map_err(|e| { log::error!("output_phrase 锁失败(process): {}", e); "无法获取文本输出锁".to_string() })?;
        text_output.process_phrase_content(&content, &p_type)
    };
    // 短锁2：执行输出（可能含 sleep，但 process 已在锁外完成）
    {
        let mut text_output = state.text_output.lock()
            .map_err(|e| { log::error!("output_phrase 锁失败(output): {}", e); "无法获取文本输出锁".to_string() })?;
        text_output.do_output(&processed, &p_type, use_clipboard)?;
    }
    log::info!("output_phrase 完成");
    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn copy_to_clipboard(content: String) -> Result<(), String> {
    log::debug!("copy_to_clipboard: content_length={}", content.chars().count());
    use arboard::Clipboard;
    let mut clipboard = Clipboard::new().map_err(|e| { log::error!("copy_to_clipboard 创建失败: {}", e); e.to_string() })?;
    clipboard.set_text(&content).map_err(|e| { log::error!("copy_to_clipboard 设置失败: {}", e); e.to_string() })?;
    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn copy_processed_text_to_clipboard(content: String, state: State<AppState>) -> Result<(), String> {
    log::debug!(
        "copy_processed_text_to_clipboard: content_length={}",
        content.chars().count()
    );
    let mut output = state.text_output.lock()
        .map_err(|e| { log::error!("copy_processed_text_to_clipboard 锁失败: {}", e); "无法获取文本输出锁".to_string() })?;
    let result = output.process_and_copy_to_clipboard(&content);
    drop(output);
    result
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn copy_image_to_clipboard(image_path: String, state: State<AppState>) -> Result<(), String> {
    log::info!("copy_image_to_clipboard: path_length={}", image_path.chars().count());
    let mut output = state.text_output.lock()
        .map_err(|e| { log::error!("copy_image_to_clipboard 锁失败: {}", e); "无法获取文本输出锁".to_string() })?;
    let result = output.copy_image_to_clipboard_cmd(&image_path);
    drop(output);
    result
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn copy_file_to_clipboard(file_paths: Vec<String>, state: State<AppState>) -> Result<(), String> {
    log::info!("copy_file_to_clipboard: {} 个文件", file_paths.len());
    let mut output = state.text_output.lock()
        .map_err(|e| { log::error!("copy_file_to_clipboard 锁失败: {}", e); "无法获取文本输出锁".to_string() })?;
    let result = output.copy_file_to_clipboard_cmd(&file_paths);
    drop(output);
    result
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn reorder_phrases(phrase_ids: Vec<String>, state: State<AppState>) -> Result<bool, String> {
    log::info!("reorder_phrases: {} 个短语", phrase_ids.len());
    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("reorder_phrases 锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let result = config_manager.reorder_phrases(phrase_ids);
    drop(config_manager);
    log::info!("reorder_phrases 完成: result={}", result);
    Ok(result)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_default_category(state: State<AppState>) -> Result<String, String> {
    let config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let result = config_manager.get_default_category();
    drop(config_manager);
    Ok(result)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn set_default_category(category_id: String, state: State<AppState>) -> Result<bool, String> {
    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let result = config_manager.set_default_category(category_id);
    drop(config_manager);
    Ok(result)
}
