// 提高 recursion_limit：递归短语执行（execute_phrase_content_recursive）与
// 过程宏/async Future 链可能超过默认 128 层，设为 1024 提供足够余量。
// rebuild-tag: 强制 generate_context! 宏重新读取 dist 资产
#![recursion_limit = "1024"]

mod config;
mod constants;
mod migration;
mod output;
mod privacy;
mod single_instance;
mod startup;
mod commands;

#[cfg(target_os = "windows")]
mod mouse_hook;

mod privilege;

use config::{ConfigManager, PhraseItem, HotkeyType, normalize_hotkey};
use output::TextOutput;
use single_instance::SingleInstance;
use std::sync::Mutex as StdMutex;
use tauri::{Manager, Emitter, State, tray::TrayIconBuilder, menu::{Menu, MenuItem, PredefinedMenuItem}};
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use std::thread;
use std::time::Duration;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

// 设计意图：AppState 混用两种锁以匹配各自的访问模式。
// - StdMutex（标准同步锁）：用于 config_manager / text_output / single_instance，
//   这些字段仅在同步快速操作中短期持有，且持有期间不会 .await，避免阻塞 tokio 运行时。
// - tokio::Mutex（异步锁）：用于 auth_manager，
//   该字段需要在 async 上下文中跨 .await 持有，使用 tokio Mutex 避免运行时死锁。
pub(crate) struct AppState {
    pub(crate) config_manager: StdMutex<ConfigManager>,
    pub(crate) text_output: StdMutex<TextOutput>,
    pub(crate) single_instance: StdMutex<SingleInstance>,
    pub(crate) exit_flag: Arc<AtomicBool>,
}

/// 执行短语而不弹出窗口
pub(crate) fn execute_phrase_without_window(phrase: &PhraseItem, state: &State<AppState>) {
    let config_manager = match state.config_manager.lock() {
        Ok(guard) => guard,
        Err(e) => {
            log::error!("execute_phrase_without_window: config_manager 锁中毒: {}", e);
            return;
        }
    };
    let settings = config_manager.get_settings();
    let all_phrases = config_manager.get_phrases();
    drop(config_manager);

    let use_clipboard = settings.map(|s| s.use_clipboard_output).unwrap_or(true);

    let mut visited = std::collections::HashSet::new();
    execute_phrase_content_recursive(phrase, &all_phrases, state, use_clipboard, &mut visited);
}

/// 递归执行短语内容（包含执行后事件）
/// 使用回溯法共享 visited 集合，避免每次递归 clone HashSet 的开销
///
/// 修复 #26：将 output_phrase 拆分为 process_phrase_content（CPU 密集，无 sleep）
/// 与 do_output（含 sleep ~600ms）两步，分两次短锁执行。
/// 间隙释放锁，让其他输出线程可插入，避免单次输出长时间持锁阻塞其他线程。
pub(crate) fn execute_phrase_content_recursive(
    phrase: &PhraseItem,
    all_phrases: &[PhraseItem],
    state: &State<AppState>,
    use_clipboard: bool,
    visited: &mut std::collections::HashSet<String>
) {
    // insert 返回 false 表示已存在（已访问过），直接返回
    if !visited.insert(phrase.id.clone()) {
        return;
    }

    // 专业版短语的快捷键只执行指定的默认内容项；索引无效时安全回退到第一项。
    let default_index = phrase.default_output_index
        .and_then(|index| usize::try_from(index).ok())
        .filter(|index| *index < phrase.content.len())
        .unwrap_or(0);
    if let Some(content_item) = phrase.content.get(default_index) {
        // 短锁1：仅做动态变量处理（CPU 密集，100+ 正则匹配，无 sleep）
        let processed = {
            let mut text_output = match state.text_output.lock() {
                Ok(guard) => guard,
                Err(e) => {
                    log::error!("execute_phrase_content_recursive: text_output 锁中毒(process): {}", e);
                    return;
                }
            };
            text_output.process_phrase_content(&content_item.text, &phrase.r#type)
        };
        // 锁已释放：此处其他线程可插入执行

        // 短锁2：执行实际输出（可能含 sleep ~600ms，但 process 已在锁外完成）
        {
            let mut text_output = match state.text_output.lock() {
                Ok(guard) => guard,
                Err(e) => {
                    log::error!("execute_phrase_content_recursive: text_output 锁中毒(output): {}", e);
                    return;
                }
            };
            if let Err(e) = text_output.do_output(&processed, &phrase.r#type, Some(use_clipboard)) {
                log::error!(
                    "短语输出失败: phrase_type={}, content_count={}, text_length={}, phrase_id={}, error_length={}",
                    privacy::safe_phrase_type(Some(&phrase.r#type)),
                    phrase.content.len(),
                    content_item.text.chars().count(),
                    privacy::redact_id(&phrase.id),
                    e.chars().count()
                );
                return;
            }
        }
        // 锁已释放，sleep 期间不阻塞其他输出

        if let Some(after_id) = &content_item.after_execute_phrase_id {
            if let Some(after_phrase) = all_phrases.iter().find(|p| p.id == *after_id) {
                thread::sleep(Duration::from_millis(content_item.after_execute_delay));
                execute_phrase_content_recursive(after_phrase, all_phrases, state, use_clipboard, visited);
            }
        }
    }

    // 回溯：移除当前节点，允许兄弟分支重新执行同一短语
    visited.remove(&phrase.id);
}

/// 根据鼠标位置找到对应的显示器
pub(crate) fn find_monitor_from_cursor_position(
    app_handle: &tauri::AppHandle,
    cursor_position: tauri::PhysicalPosition<f64>,
) -> Option<tauri::Monitor> {
    let monitors = app_handle.available_monitors().ok()?;

    for monitor in monitors {
        let position = monitor.position();
        let size = monitor.size();

        // 检查鼠标是否在这个显示器的范围内
        let x_in_range = cursor_position.x >= position.x as f64
            && cursor_position.x < (position.x + size.width as i32) as f64;
        let y_in_range = cursor_position.y >= position.y as f64
            && cursor_position.y < (position.y + size.height as i32) as f64;

        if x_in_range && y_in_range {
            return Some(monitor);
        }
    }

    // 如果找不到，返回主显示器
    app_handle.primary_monitor().ok()?
}

/// 计算窗口位置（支持多屏）
pub(crate) fn calculate_window_position(
    app_handle: &tauri::AppHandle,
    cursor_position: tauri::PhysicalPosition<f64>,
    window_size: tauri::PhysicalSize<u32>,
) -> Option<tauri::PhysicalPosition<i32>> {
    // 根据鼠标位置找到对应的显示器
    let monitor = find_monitor_from_cursor_position(app_handle, cursor_position)?;
    let work_area = monitor.work_area();

    let mut x = cursor_position.x as i32 - (window_size.width / 2) as i32;
    let mut y = cursor_position.y as i32 - (window_size.height / 2) as i32;

    // 确保窗口在工作区域内
    if x < work_area.position.x {
        x = work_area.position.x;
    }
    if x + window_size.width as i32 > work_area.position.x + work_area.size.width as i32 {
        x = work_area.position.x + work_area.size.width as i32 - window_size.width as i32;
    }
    if y < work_area.position.y {
        y = work_area.position.y;
    }
    if y + window_size.height as i32 > work_area.position.y + work_area.size.height as i32 {
        y = work_area.position.y + work_area.size.height as i32 - window_size.height as i32;
    }

    Some(tauri::PhysicalPosition { x, y })
}

/// 显示窗口：计算鼠标所在显示器位置并居中显示
pub(crate) fn show_window_at_cursor(app_handle: &tauri::AppHandle, window: &tauri::WebviewWindow) {
    if let Ok(window_size) = window.inner_size() {
        if let Ok(cursor_position) = window.cursor_position() {
            if let Some(position) = calculate_window_position(app_handle, cursor_position, window_size) {
                let _ = window.set_position(tauri::Position::Physical(position));
            }
        }
    }
    let _ = window.set_skip_taskbar(true);
    // 先同步为不可聚焦，再通知前端。工具页收到 window-shown 后可按自身状态
    // 重新启用焦点并激活窗口，避免事件顺序导致最终又被设回 false。
    let _ = window.set_focusable(false);
    let _ = app_handle.emit("focusable-changed", false);
    let _ = window.show();
    let _ = app_handle.emit("window-shown", ());
}

/// 请求前端根据当前页面状态激活窗口。工具页会获得焦点，主短语页仍保持
/// 不抢占外部输入目标的行为。
pub(crate) fn request_window_activation(app_handle: &tauri::AppHandle) {
    let _ = app_handle.emit("window-activation-requested", ());
}

/// 将主快捷键的切换意图交给前端判断。主短语页刻意不可聚焦，不能使用
/// `WebviewWindow::is_focused()` 判断是否应隐藏；工具页则需要区分“已在前台”
/// 和“被其他程序遮挡”两种状态。
pub(crate) fn request_window_toggle(app_handle: &tauri::AppHandle) {
    let _ = app_handle.emit("window-toggle-requested", ());
}

/// 重新注册所有快捷键（包括主窗口快捷键和短语快捷键）
pub(crate) fn refresh_all_hotkeys(app_handle: &tauri::AppHandle, state: &State<AppState>) -> Result<(), String> {
    // 注销所有快捷键
    let _ = app_handle.global_shortcut().unregister_all();

    // 获取配置
    let (hotkeys, phrases) = {
        let config_manager = state.config_manager.lock()
            .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
        let hotkeys = config_manager.get_hotkeys();
        let phrases = config_manager.get_phrases();
        drop(config_manager);
        (hotkeys, phrases)
    };

    #[cfg(target_os = "windows")]
    mouse_hook::set_enabled(hotkeys.iter().any(|hotkey| {
        hotkey.enabled && hotkey.hotkey_type == HotkeyType::MouseMiddle
    }));

    let mut failures = Vec::new();
    // 注册主窗口快捷键（键盘快捷键）
    for hotkey in &hotkeys {
        if hotkey.enabled && hotkey.hotkey_type == HotkeyType::Keyboard && !hotkey.key.is_empty() {
            let normalized_key = normalize_hotkey(&hotkey.key);
            log::debug!(
                "注册快捷键: source_length={}, normalized_length={}",
                hotkey.key.chars().count(),
                normalized_key.chars().count()
            );
            if let Err(e) = app_handle.global_shortcut().register(normalized_key.as_str()) {
                log::warn!(
                    "注册快捷键失败: hotkey_length={}, error_length={}",
                    hotkey.key.chars().count(),
                    e.to_string().chars().count()
                );
                failures.push(format!(
                    "keyboard_hotkey(len={}): {}",
                    hotkey.key.chars().count(),
                    e
                ));
            } else {
                log::debug!(
                    "注册快捷键成功: hotkey_length={}",
                    hotkey.key.chars().count()
                );
            }
        }
    }

    // 注册短语快捷键
    let global_shortcut = app_handle.global_shortcut();
    for phrase in &phrases {
        if let Some(shortcut) = &phrase.shortcut {
            if !shortcut.is_empty() {
                if let Err(e) = global_shortcut.register(shortcut.as_str()) {
                    log::warn!(
                        "注册短语快捷键失败: shortcut_length={}, phrase_id={}, error_length={}",
                        shortcut.chars().count(),
                        privacy::redact_id(&phrase.id),
                        e.to_string().chars().count()
                    );
                    failures.push(format!(
                        "phrase_shortcut(len={}, id={}): {}",
                        shortcut.chars().count(),
                        privacy::redact_id(&phrase.id),
                        e
                    ));
                }
            }
        }
    }

    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!("快捷键被占用或存在冲突：{}", failures.join("；")))
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 权限提升与 UAC 自启动仅适用于 Windows；
    // 在 macOS / Linux 上跳过，避免执行无意义的权限检查语义。
    #[cfg(target_os = "windows")]
    {
        privilege::ensure_admin_and_autostart();
    }

    let single_instance = SingleInstance::new();

    if single_instance.is_already_running() {
        single_instance.notify_existing_instance();
        return;
    }

    let config_manager = ConfigManager::new(None);
    let text_output = TextOutput::new();

    let data_dir = config_manager.data_dir();

    // 统一日志目录：数据根目录/logs（与应用数据路径一致）
    let log_dir = data_dir.join("logs");
    if let Err(e) = std::fs::create_dir_all(&log_dir) {
        eprintln!("创建日志目录失败: {}", e);
    }
    // 日志文件轮转：主日志超过 5MB 时重命名归档，仅保留最近 5 份归档
    let log_file_path = log_dir.join("quick_phrase.log");
    if let Ok(meta) = std::fs::metadata(&log_file_path) {
        if meta.len() > 5_000_000 {
            let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
            let _ = std::fs::rename(&log_file_path, log_dir.join(format!("quick_phrase_{}.log", ts)));
        }
    }
    // 清理过旧的日志归档（保留最近 5 份归档 + 主日志）
    if let Ok(entries) = std::fs::read_dir(&log_dir) {
        let mut archived: Vec<std::path::PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.starts_with("quick_phrase_") && n.ends_with(".log") && n != "quick_phrase.log")
                    .unwrap_or(false)
            })
            .collect();
        archived.sort();
        while archived.len() > 5 {
            let _ = std::fs::remove_file(archived.remove(0));
        }
    }
    let log_output: Box<dyn std::io::Write + Send> = match fern::log_file(&log_file_path) {
        Ok(f) => Box::new(f),
        Err(e) => {
            // 日志文件打开失败时退化为空输出，避免阻塞启动
            eprintln!("打开日志文件失败: {}", e);
            Box::new(std::io::sink())
        }
    };
    let file_dispatch = fern::Dispatch::new()
        .format(|out, message, record| {
            out.finish(format_args!(
                "[{}][{}][{}] {}",
                chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                record.level(),
                record.target(),
                message
            ))
        })
        .chain(log_output);

    let exit_flag = Arc::new(AtomicBool::new(false));



    tauri::Builder::default()
        .plugin({
            let log_builder = tauri_plugin_log::Builder::new()
                .targets([
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout),
                    // 文件日志写入数据根目录/logs（与应用数据路径统一，见上方 file_dispatch）
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Dispatch(file_dispatch)),
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Webview),
                ])
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal);

            #[cfg(debug_assertions)]
            let log_builder = log_builder.level(log::LevelFilter::Debug);

            #[cfg(not(debug_assertions))]
            let log_builder = log_builder.level(log::LevelFilter::Info);

            log_builder.build()
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, shortcut, event| {
            use tauri_plugin_global_shortcut::ShortcutState;

            let shortcut_str = shortcut.into_string();

            if event.state() == ShortcutState::Pressed {
                let state = app.state::<AppState>();

                let config_manager = match state.config_manager.lock() {
                    Ok(guard) => guard,
                    Err(e) => {
                        log::error!("快捷键处理: config_manager 锁中毒: {}", e);
                        return;
                    }
                };

                let normalized_shortcut = normalize_hotkey(&shortcut_str);
                log::debug!(
                    "收到快捷键: source_length={}, normalized_length={}",
                    shortcut_str.chars().count(),
                    normalized_shortcut.chars().count()
                );

                // 检查是否匹配任何一个启用的键盘快捷键（避免 clone 整个 hotkeys Vec）
                let is_main_hotkey = config_manager.matches_keyboard_hotkey(&normalized_shortcut);

                // 若不是主快捷键，查找匹配的短语（避免 clone 整个 phrases Vec）
                let matched_phrase = if !is_main_hotkey {
                    config_manager.find_phrase_by_shortcut(&normalized_shortcut)
                } else {
                    None
                };
                drop(config_manager);

                if is_main_hotkey {
                    if let Some(window) = app.get_webview_window("main") {
                        if let Ok(is_visible) = window.is_visible() {
                            if is_visible {
                                request_window_toggle(app);
                            } else {
                                show_window_at_cursor(app, &window);
                            }
                        }
                    }
                    return;
                }

                if let Some(phrase) = matched_phrase {
                    // 在独立线程中执行短语，避免持锁 sleep 阻塞 Tauri 事件循环
                    let app_clone = app.clone();
                    std::thread::spawn(move || {
                        let thread_state = app_clone.state::<AppState>();
                        execute_phrase_without_window(&phrase, &thread_state);
                    });
                }
            }
        }).build())
        .manage(AppState {
            config_manager: StdMutex::new(config_manager),
            text_output: StdMutex::new(text_output),
            single_instance: StdMutex::new(single_instance),
            exit_flag: exit_flag.clone(),
        })
        .invoke_handler(tauri::generate_handler![
            commands::window::get_app_version,
            commands::phrase::get_phrases,
            commands::phrase::get_dynamic_variable_names,
            commands::category::get_categories,
            commands::phrase::add_phrase,
            commands::phrase::update_phrase,
            commands::phrase::delete_phrase,
            commands::phrase::restore_phrase,
            commands::category::add_category,
            commands::category::update_category,
            commands::category::delete_category,
            commands::category::restore_category,
            commands::phrase::output_phrase,
            commands::settings::get_settings,
            commands::settings::reload_config,
            commands::settings::update_settings,
            commands::window::toggle_window,
            commands::phrase::reorder_phrases,
            commands::category::reorder_categories,
            commands::hotkey::update_hotkey,
            commands::io::export_data,
            commands::io::import_data,
            commands::settings::get_config_path,
            commands::settings::change_config_path,
            commands::window::open_file_location,
            commands::window::open_file,
            commands::phrase::copy_to_clipboard,
            commands::phrase::copy_processed_text_to_clipboard,
            commands::phrase::copy_image_to_clipboard,
            commands::phrase::copy_file_to_clipboard,
            commands::hotkey::refresh_phrase_shortcuts,
            commands::window::set_focusable,
            commands::phrase::get_default_category,
            commands::phrase::set_default_category,
            commands::hotkey::get_hotkeys,
            commands::hotkey::update_hotkeys,
            commands::hotkey::add_hotkey,
            commands::hotkey::delete_hotkey,
            commands::hotkey::toggle_hotkey,
            commands::settings::get_log_dir,
            commands::settings::debug_log,
            commands::settings::get_data_dir,
            commands::backup::get_default_backup_dir,
            commands::backup::list_backups,
            commands::backup::read_backup,
            commands::backup::delete_backup,
            commands::backup::cleanup_backups,
            commands::backup::create_backup,
            commands::backup::replace_user_content,
            commands::io::write_text_file,
            commands::io::read_text_file,
            commands::window::log_frontend,
        ])
        .setup(move |app| {
            let app_handle = app.app_handle().clone();

            // 窗口初始化时设置为不可获取焦点且不在任务栏显示
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_skip_taskbar(true);
                let _ = window.set_focusable(false);
            }

            let state = app.state::<AppState>();

            // 全局鼠标中键监听：设置启用后，在桌面和任意外部程序中点击中键均可唤出窗口。
            #[cfg(target_os = "windows")]
            mouse_hook::start(app.app_handle().clone());

            if let Ok(mut single_instance) = state.single_instance.lock() {
                let _ = single_instance.start_server(move || {
                    if let Some(window) = app_handle.get_webview_window("main") {
                        // 统一使用 show_window_at_cursor，与托盘点击/快捷键唤出行为一致
                        show_window_at_cursor(&app_handle, &window);
                    }
                });
            }

            let show_item = MenuItem::with_id(app, "show", "显示", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &PredefinedMenuItem::separator(app)?, &quit_item])?;

            let default_icon = app.default_window_icon().cloned();
            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false);
            if let Some(icon) = default_icon {
                tray_builder = tray_builder.icon(icon);
            }
            let _tray = tray_builder
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            show_window_at_cursor(app, &window);
                        }
                    }
                    "quit" => {
                        let state = app.state::<AppState>();

                        // 设置退出标志
                        state.exit_flag.store(true, Ordering::SeqCst);

                        // 关闭 ConfigManager：drop sender 并 join 写线程，
                        // 确保 pending 的配置保存任务落盘，避免数据丢失（H9/H28）。
                        // shutdown 内部 join 写线程可能阻塞至写完成，
                        // 因此不再需要额外的 sleep(200ms) 宽限时间。
                        if let Ok(cm) = state.config_manager.lock() {
                            cm.shutdown();
                        }

                        // 停止单例服务器
                        if let Ok(mut single_instance) = state.single_instance.lock() {
                            single_instance.stop();
                        }

                        // 退出应用
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::Click {
                        button: tauri::tray::MouseButton::Left,
                        button_state: tauri::tray::MouseButtonState::Up,
                        ..
                    } = event {
                        if let Some(window) = tray.app_handle().get_webview_window("main") {
                            if window.is_visible().unwrap_or(false) {
                                request_window_activation(tray.app_handle());
                            } else {
                                show_window_at_cursor(tray.app_handle(), &window);
                            }
                        }
                    }
                })
                .build(app)?;

            // 注册所有启用的快捷键：复用 refresh_all_hotkeys，避免与命令处理重复实现逻辑
            // 锁中毒等致命错误应终止启动并暴露问题，避免静默失败后用户无快捷键可用
            // 注意：上方 app_handle 已被 start_server 闭包 move，此处重新获取
            let app_handle_for_hotkey = app.app_handle();
            if let Err(e) = refresh_all_hotkeys(&app_handle_for_hotkey, &state) {
                return Err(e.into());
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.set_skip_taskbar(true);
                let _ = window.hide();
                api.prevent_close();
            }
            if let tauri::WindowEvent::Resized { .. } = event {
                if window.is_minimized().unwrap_or(false) {
                    let _ = window.set_skip_taskbar(true);
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
