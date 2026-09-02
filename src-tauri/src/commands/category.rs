use tauri::State;
use crate::AppState;
use crate::config::Category;
use crate::privacy::redact_id;

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_categories(state: State<AppState>) -> Result<Vec<Category>, String> {
    let config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("get_categories 锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let categories = config_manager.get_categories();
    drop(config_manager);
    log::debug!("get_categories 返回 {} 个分类", categories.len());
    Ok(categories)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn add_category(name: String, state: State<AppState>) -> Result<Option<Category>, String> {
    log::info!("add_category 调用: name_length={}", name.chars().count());
    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("add_category 锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let result = config_manager.add_category(name);
    drop(config_manager);
    log::info!(
        "add_category 完成: category_id={}",
        result.as_ref().map(|category| redact_id(&category.id)).unwrap_or_else(|| "<none>".to_string())
    );
    Ok(result)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn update_category(category_id: String, name: String, state: State<AppState>) -> Result<bool, String> {
    let redacted_category_id = redact_id(&category_id);
    log::info!("update_category 调用: category_id={}, name_length={}", redacted_category_id, name.chars().count());
    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("update_category 锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let result = config_manager.update_category(category_id.clone(), name);
    drop(config_manager);
    log::info!("update_category 完成: category_id={}, result={}", redacted_category_id, result);
    Ok(result)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn delete_category(category_id: String, state: State<AppState>) -> Result<bool, String> {
    let redacted_category_id = redact_id(&category_id);
    log::info!("delete_category 调用: category_id={}", redacted_category_id);
    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("delete_category 锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let result = config_manager.delete_category(&category_id);
    drop(config_manager);
    log::info!("delete_category 完成: category_id={}, result={}", redacted_category_id, result);
    Ok(result)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn restore_category(category: Category, phrase_ids: Vec<String>, state: State<AppState>) -> Result<bool, String> {
    let mut manager = state.config_manager.lock().map_err(|_| "无法获取配置管理器锁".to_string())?;
    Ok(manager.restore_category(category, phrase_ids))
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn reorder_categories(category_ids: Vec<String>, state: State<AppState>) -> Result<bool, String> {
    log::info!("reorder_categories: {} 个分类", category_ids.len());
    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let result = config_manager.reorder_categories(category_ids);
    drop(config_manager);
    log::info!("reorder_categories 完成: result={}", result);
    Ok(result)
}
