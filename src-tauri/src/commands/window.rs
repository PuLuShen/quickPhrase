use tauri::{Manager, State};
use crate::AppState;
use crate::{request_window_toggle, show_window_at_cursor};

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn toggle_window(app_handle: tauri::AppHandle, _state: State<AppState>) -> Result<(), String> {
    log::info!("toggle_window 调用");
    if let Some(window) = app_handle.get_webview_window("main") {
        if let Ok(is_visible) = window.is_visible() {
            if is_visible {
                request_window_toggle(&app_handle);
            } else {
                show_window_at_cursor(&app_handle, &window);
            }
        }
    }
    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn set_focusable(app_handle: tauri::AppHandle, focusable: bool) -> Result<(), String> {
    if let Some(window) = app_handle.get_webview_window("main") {
        window.set_focusable(focusable)
            .map_err(|e| format!("设置窗口焦点状态失败: {}", e))?;
    }
    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_app_version() -> String {
    let v = crate::constants::APP_VERSION.to_string();
    log::debug!("get_app_version: {}", v);
    v
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn open_file_location(path: String) -> bool {
    let path = std::path::Path::new(&path);

    if !path.exists() {
        return false;
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // 使用 raw_arg 避免 std::process::Command 自动加引号导致 explorer 解析异常；
        // 路径用双引号包裹以兼容含逗号的路径（explorer 以逗号分隔参数）。
        std::process::Command::new("explorer")
            .raw_arg(format!("/select,\"{}\"", path.to_string_lossy()))
            .spawn()
            .is_ok()
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R", &path.to_string_lossy()])
            .spawn()
            .is_ok()
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(parent) = path.parent() {
            std::process::Command::new("xdg-open")
                .arg(parent)
                .spawn()
                .is_ok()
        } else {
            false
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        false
    }
}

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn open_file(path: String) -> bool {
    let path = std::path::Path::new(&path);

    if !path.exists() {
        return false;
    }

    #[cfg(target_os = "windows")]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr;
        use winapi::um::shellapi::ShellExecuteW;
        use winapi::um::winuser::SW_SHOWNORMAL;

        let operation: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
        let wide_path: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let result = unsafe {
            ShellExecuteW(
                ptr::null_mut(),
                operation.as_ptr(),
                wide_path.as_ptr(),
                ptr::null(),
                ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        (result as isize) > 32
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(path).spawn().is_ok()
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open").arg(path).spawn().is_ok()
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        false
    }
}

/// 前端日志记录命令 - 用于前端追踪执行流程
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn log_frontend(message: String, level: Option<String>) {
    let level = level.unwrap_or_else(|| "info".to_string());
    let message_length = message.chars().count();
    match level.as_str() {
        "error" => log::error!("[前端] message_length={}", message_length),
        "warn" => log::warn!("[前端] message_length={}", message_length),
        "debug" => log::debug!("[前端] message_length={}", message_length),
        _ => log::info!("[前端] message_length={}", message_length),
    }
}
