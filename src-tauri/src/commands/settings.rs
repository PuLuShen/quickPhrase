use tauri::State;
use crate::AppState;
use crate::config::UserData;

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_settings(state: State<AppState>) -> Result<Option<UserData>, String> {
    let config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let settings = config_manager.get_settings();
    drop(config_manager);
    Ok(settings)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn reload_config(state: State<AppState>) -> Result<bool, String> {
    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("reload_config 锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    config_manager.reload_from_disk()?;
    Ok(true)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn update_settings(theme_name: Option<String>, keep_window_open: Option<bool>, language: Option<String>, password_length: Option<i32>, password_uppercase: Option<bool>, password_lowercase: Option<bool>, password_digits: Option<bool>, password_symbols: Option<bool>, password_exclude_chars: Option<String>, hotkey: Option<String>, use_clipboard_output: Option<bool>, window_opacity: Option<f64>, backup_path: Option<String>, data_path: Option<String>, daily_quote: Option<String>, state: State<AppState>) -> Result<bool, String> {
    log::info!(
        "update_settings 调用: theme_length={}, language_length={}, hotkey_length={}, backup_path_length={}, data_path_length={}, daily_quote_length={}",
        theme_name.as_deref().map_or(0, |value| value.chars().count()),
        language.as_deref().map_or(0, |value| value.chars().count()),
        hotkey.as_deref().map_or(0, |value| value.chars().count()),
        backup_path.as_deref().map_or(0, |value| value.chars().count()),
        data_path.as_deref().map_or(0, |value| value.chars().count()),
        daily_quote.as_deref().map_or(0, |value| value.chars().count())
    );
    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("update_settings 锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let success = config_manager.update_settings(theme_name, keep_window_open, language, password_length, password_uppercase, password_lowercase, password_digits, password_symbols, password_exclude_chars, hotkey, use_clipboard_output, window_opacity, backup_path, data_path, daily_quote);
    drop(config_manager);

    log::info!("update_settings 完成: success={}", success);
    Ok(success)
}

/// 获取当前生效的数据根目录（config/backups/logs 等数据的存放位置）
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_data_dir(state: State<AppState>) -> Result<String, String> {
    let config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let dir = config_manager.data_dir();
    drop(config_manager);
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_config_path(state: State<AppState>) -> Result<String, String> {
    let config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let path = config_manager.get_config_path();
    drop(config_manager);
    Ok(path)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn change_config_path(new_path: String, state: State<AppState>) -> Result<bool, String> {
    let mut config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let result = config_manager.change_config_path(new_path);
    drop(config_manager);
    Ok(result)
}

/// 获取日志文件目录路径（数据根目录/logs，与应用数据路径统一）
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_log_dir(state: State<AppState>) -> Result<String, String> {
    let config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let dir = config_manager.log_dir();
    drop(config_manager);
    Ok(dir.to_string_lossy().to_string())
}

/// 前端调试日志入口
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn debug_log(message: String) {
    log::info!("[FRONTEND] message_length={}", message.chars().count());
}
