use tauri::State;
use crate::AppState;
use crate::config::HotkeyConfig;
use crate::refresh_all_hotkeys;

/// 重新注册所有短语快捷键（当短语更新时调用）
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn refresh_phrase_shortcuts(app_handle: tauri::AppHandle, state: State<AppState>) -> Result<(), String> {
    log::info!("refresh_phrase_shortcuts 调用");
    let result = refresh_all_hotkeys(&app_handle, &state);
    if result.is_ok() {
        log::info!("refresh_phrase_shortcuts 成功");
    } else {
        log::error!("refresh_phrase_shortcuts 失败: {:?}", result);
    }
    result
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn update_hotkey(
    hotkey: String,
    app_handle: tauri::AppHandle,
    state: State<AppState>
) -> Result<bool, String> {
    log::info!("update_hotkey: hotkey_length={}", hotkey.chars().count());

    // 先更新配置中的 hotkey（仅更新 hotkey 字段，其他字段保持不变）
    // 这样即使后续 refresh 失败，配置已持久化，下次启动会恢复
    {
        let mut config_manager = state.config_manager.lock()
            .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
        let success = config_manager.update_settings(
            None, None, None, None, None, None, None, None, None,
            Some(hotkey.clone()), None, None, None, None, None,
        );
        if !success {
            return Err("更新快捷键配置失败".to_string());
        }
    }

    // 从配置重建所有快捷键（refresh_all_hotkeys 会先 unregister_all 再按配置注册所有）
    // 相比原先“先注销全部再注册单个”，此方式在注册失败时也仅丢失本次注册，
    // 而不会清空其他已配置的快捷键（下次启动会从配置恢复全部）。
    match refresh_all_hotkeys(&app_handle, &state) {
        Ok(_) => { log::info!("update_hotkey 成功"); Ok(true) },
        Err(e) => {
            log::error!("update_hotkey refresh 失败: error_length={}", e.chars().count());
            Err(e)
        }
    }
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_hotkeys(state: State<AppState>) -> Result<Vec<HotkeyConfig>, String> {
    let config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let hotkeys = config_manager.get_hotkeys();
    drop(config_manager);
    Ok(hotkeys)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn update_hotkeys(
    hotkeys: Vec<HotkeyConfig>,
    app_handle: tauri::AppHandle,
    state: State<AppState>
) -> Result<bool, String> {
    let previous = {
        let manager = state.config_manager.lock().map_err(|_| "无法获取配置管理器锁".to_string())?;
        manager.get_hotkeys()
    };
    // 更新配置
    {
        let mut config_manager = state.config_manager.lock()
            .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
        let success = config_manager.update_hotkeys(hotkeys.clone());
        drop(config_manager);

        if !success {
            return Err("更新快捷键配置失败".to_string());
        }
    }

    // 重新注册所有快捷键
    if let Err(error) = refresh_all_hotkeys(&app_handle, &state) {
        if let Ok(mut manager) = state.config_manager.lock() {
            manager.update_hotkeys(previous);
        }
        let _ = refresh_all_hotkeys(&app_handle, &state);
        return Err(error);
    }

    Ok(true)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn add_hotkey(
    hotkey_config: HotkeyConfig,
    app_handle: tauri::AppHandle,
    state: State<AppState>
) -> Result<bool, String> {
    // 添加快捷键到配置
    {
        let mut config_manager = state.config_manager.lock()
            .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
        let success = config_manager.add_hotkey(hotkey_config);
        drop(config_manager);

        if !success {
            return Err("添加快捷键失败".to_string());
        }
    }

    // 重新注册所有快捷键
    refresh_all_hotkeys(&app_handle, &state)?;

    Ok(true)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn delete_hotkey(
    hotkey_id: String,
    app_handle: tauri::AppHandle,
    state: State<AppState>
) -> Result<bool, String> {
    // 从配置中删除快捷键
    {
        let mut config_manager = state.config_manager.lock()
            .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
        let success = config_manager.delete_hotkey(&hotkey_id);
        drop(config_manager);

        if !success {
            return Err("删除快捷键失败".to_string());
        }
    }

    // 重新注册所有快捷键
    refresh_all_hotkeys(&app_handle, &state)?;

    Ok(true)
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn toggle_hotkey(
    hotkey_id: String,
    enabled: bool,
    app_handle: tauri::AppHandle,
    state: State<AppState>
) -> Result<bool, String> {
    // 更新快捷键启用状态
    {
        let mut config_manager = state.config_manager.lock()
            .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
        let success = config_manager.toggle_hotkey(&hotkey_id, enabled);
        drop(config_manager);

        if !success {
            return Err("更新快捷键状态失败".to_string());
        }
    }

    // 重新注册所有快捷键
    refresh_all_hotkeys(&app_handle, &state)?;

    Ok(true)
}
