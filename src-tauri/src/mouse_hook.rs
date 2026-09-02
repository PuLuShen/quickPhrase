//! Windows 全局鼠标中键监听。
//!
//! 低级钩子回调只投递轻量事件，配置读取和窗口操作在独立工作线程中完成，
//! 避免阻塞系统鼠标输入链路。

use crate::{request_window_toggle, show_window_at_cursor};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, SyncSender, TrySendError};
use std::sync::OnceLock;
use tauri::Manager;
use winapi::shared::minwindef::{LPARAM, LRESULT, WPARAM};
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::winuser::{
    CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, HC_ACTION, MSG, WH_MOUSE_LL, WM_MBUTTONDOWN, WM_MBUTTONUP,
};

static MIDDLE_CLICK_TX: OnceLock<SyncSender<()>> = OnceLock::new();
static MIDDLE_MOUSE_ENABLED: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_enabled(enabled: bool) {
    MIDDLE_MOUSE_ENABLED.store(enabled, Ordering::Release);
}

unsafe extern "system" fn mouse_hook_proc(code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if code == HC_ACTION && MIDDLE_MOUSE_ENABLED.load(Ordering::Acquire) {
        if w_param == WM_MBUTTONDOWN as usize {
            if let Some(sender) = MIDDLE_CLICK_TX.get() {
                match sender.try_send(()) {
                    Ok(()) | Err(TrySendError::Full(())) => {}
                    Err(TrySendError::Disconnected(())) => {
                        log::warn!("全局鼠标中键处理线程已停止");
                    }
                }
            }
        }
        // 独占中键快捷键：同时吞掉按下和松开，避免外部程序进入自动滚动状态。
        if w_param == WM_MBUTTONDOWN as usize || w_param == WM_MBUTTONUP as usize {
            return 1;
        }
    }
    CallNextHookEx(null_mut(), code, w_param, l_param)
}

pub(crate) fn start(app_handle: tauri::AppHandle) {
    let (sender, receiver) = sync_channel(1);
    if MIDDLE_CLICK_TX.set(sender).is_err() {
        return;
    }

    let worker_handle = app_handle.clone();
    std::thread::spawn(move || {
        while receiver.recv().is_ok() {
            if let Some(window) = worker_handle.get_webview_window("main") {
                match window.is_visible() {
                    // 与键盘主快捷键走同一条前端切换链路。主短语页是不可
                    // 聚焦窗口，不能在这里用 is_focused() 判断显示/隐藏。
                    Ok(true) => request_window_toggle(&worker_handle),
                    Ok(false) => show_window_at_cursor(&worker_handle, &window),
                    Err(error) => log::error!("鼠标中键读取窗口状态失败: {}", error),
                }
            }
        }
    });

    std::thread::spawn(move || unsafe {
        let hook = SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(mouse_hook_proc),
            GetModuleHandleW(null_mut()),
            0,
        );
        if hook.is_null() {
            log::error!("安装全局鼠标中键钩子失败: {}", std::io::Error::last_os_error());
            return;
        }
        log::info!("全局鼠标中键监听已启动");
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        UnhookWindowsHookEx(hook);
    });
}
