//! 输出模块入口。
//!
//! 保留 `TextOutput` struct 及其核心实现（键盘模拟、剪贴板粘贴、各类输出分发），
//! 将动态变量替换、剪贴板恢复、Windows DIB 构造、纯函数辅助等拆分至各子模块。
//!
//! 公共 API：
//! - `TextOutput` struct
//! - `TextOutput::new()` / `process_phrase_content` / `do_output`
//!   / `process_and_copy_to_clipboard` / `copy_image_to_clipboard_cmd`
//!   / `copy_file_to_clipboard_cmd`
//! - 通过 `pub use` 重新导出 `data::*` / `regex::*`，保持外部引用兼容

use arboard::Clipboard;
use enigo::{
    Direction::{Click, Press, Release},
    Enigo, Key, Keyboard, Settings,
};
use std::collections::HashMap;
use std::path::Path;
use std::thread;
use std::time::Duration;

mod clipboard;
mod data;
mod format;
mod regex;
mod variables;
mod windows_dib;

#[allow(unused_imports)]
pub use data::*;
#[allow(unused_imports)]
pub use regex::*;

pub fn dynamic_variable_names() -> Vec<String> {
    variables::SIMPLE_VARIABLE_NAMES.iter().map(|name| (*name).to_string()).collect()
}

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
#[cfg(target_os = "windows")]
use winapi::um::winbase::*;
#[cfg(target_os = "windows")]
use winapi::um::winuser::*;
#[cfg(target_os = "windows")]
use std::ptr;

pub struct TextOutput {
    // 低优先级 #1：enigo 包为 Option，初始化失败时 log::error! 并置 None，
    // 键盘操作方法在 None 时记录警告并提前返回，避免 panic 终止进程。
    enigo: Option<Enigo>,
    counters: HashMap<String, i64>,
}

impl TextOutput {
    pub fn new() -> Self {
        Self {
            enigo: match Enigo::new(&Settings::default()) {
                Ok(e) => Some(e),
                Err(e) => {
                    log::error!("Enigo 初始化失败: {:?}，键盘模拟功能将不可用", e);
                    None
                }
            },
            counters: HashMap::new(),
        }
    }

    /// 执行 Ctrl+V 粘贴操作，保证 Control 键一定被释放（避免卡键）
    fn paste_via_keyboard(&mut self) -> Result<(), String> {
        let enigo = match self.enigo.as_mut() {
            Some(e) => e,
            None => {
                log::warn!("Enigo 不可用，跳过粘贴操作");
                return Err("键盘模拟功能不可用".to_string());
            }
        };
        if enigo.key(Key::Control, Press).is_err() {
            log::warn!("按下 Control 键失败");
            return Err("无法按下 Control 键".to_string());
        }
        if enigo.key(Key::Unicode('v'), Click).is_err() {
            let _ = enigo.key(Key::Control, Release);
            return Err("无法模拟粘贴快捷键".to_string());
        }
        // 始终尝试释放 Control 键，避免卡键
        let _ = enigo.key(Key::Control, Release);
        Ok(())
    }

    /// 处理动态变量占位符（`{{变量}}`），返回处理后的内容。
    /// 调用方可在短锁中调用此方法处理内容，释放锁后再短锁调用 `do_output` 执行输出，
    /// 避免 process 的 CPU 密集计算与 output 的 sleep 长时间持锁。
    /// "key" 类型不处理（按键序列无需变量替换）。
    pub fn process_phrase_content(&mut self, content: &str, phrase_type: &str) -> String {
        if phrase_type == "key" {
            return content.to_string();
        }
        self.process_dynamic_phrase(content)
    }

    /// 执行已处理内容的输出（不调用 process_dynamic_phrase）。
    /// 调用方应先调用 `process_phrase_content` 处理动态变量。
    pub fn do_output(&mut self, processed: &str, phrase_type: &str, use_clipboard: Option<bool>) -> Result<(), String> {
        match phrase_type {
            "image" => self.output_image(processed),
            "file" => self.output_file(processed),
            "key" => self.output_key(processed),
            "webpage" => self.output_webpage(processed),
            "application" => self.output_application(processed),
            "text" | "" => self.output_text(processed, use_clipboard.unwrap_or(true)),
            _ => Err(format!("不支持的短语类型: {}", phrase_type)),
        }
    }

    pub fn copy_image_to_clipboard_cmd(&mut self, image_path: &str) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            if !Path::new(image_path).exists() {
                return Err("图片文件不存在".to_string());
            }
            if self.copy_image_to_clipboard(image_path) {
                Ok(())
            } else {
                Err("复制图片失败".to_string())
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err("当前平台不支持图片复制".to_string())
        }
    }

    pub fn copy_file_to_clipboard_cmd(&mut self, file_paths: &[String]) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            let valid_paths: Vec<&str> = file_paths
                .iter()
                .filter(|p| Path::new(p).exists())
                .map(|p| p.as_str())
                .collect();

            if valid_paths.is_empty() {
                return Err("没有有效的文件路径".to_string());
            }

            if self.copy_files_to_clipboard(&valid_paths) {
                Ok(())
            } else {
                Err("复制文件失败".to_string())
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err("当前平台不支持文件复制".to_string())
        }
    }

    pub fn output_text(&mut self, text: &str, use_clipboard: bool) -> Result<(), String> {
        // 注：动态变量处理已由调用方通过 process_phrase_content 完成，
        // do_output 传入的 text 即为处理后的内容，此处直接输出避免双重处理。
        if use_clipboard {
            self.type_via_clipboard(text)
        } else {
            self.type_directly(text)
        }
    }

    fn type_directly(&mut self, text: &str) -> Result<(), String> {
        // 统一使用剪贴板方式输出，避免中文输入法干扰
        self.type_via_clipboard(text)
    }

    #[cfg(target_os = "windows")]
    fn output_image(&mut self, path: &str) -> Result<(), String> {
        // 动态变量已由调用方处理，path 即为处理后的内容
        let paths: Vec<&str> = path
            .split(';')
            .map(|p| p.trim())
            .filter(|p| !p.is_empty())
            .collect();

        if paths.is_empty() {
            return Err("图片路径为空".to_string());
        }

        let valid_paths: Vec<&str> = paths
            .iter()
            .filter(|p| Path::new(p).exists())
            .cloned()
            .collect();

        if valid_paths.is_empty() {
            return Err("图片文件不存在".to_string());
        }

        if valid_paths.len() == 1 {
            if self.copy_image_to_clipboard(valid_paths[0]) {
                thread::sleep(Duration::from_millis(100));
                self.paste_via_keyboard()?;
                thread::sleep(Duration::from_millis(100));
                self.clear_clipboard();
            } else {
                return Err("复制图片失败".to_string());
            }
        } else {
            if self.copy_files_to_clipboard(&valid_paths) {
                thread::sleep(Duration::from_millis(100));
                self.paste_via_keyboard()?;
            } else {
                return Err("复制图片文件失败".to_string());
            }
        }
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    fn output_image(&mut self, path: &str) -> Result<(), String> {
        // 动态变量已由调用方处理，path 即为处理后的内容
        self.type_via_clipboard(path);
    }

    #[cfg(target_os = "windows")]
    fn output_file(&mut self, path: &str) -> Result<(), String> {
        // 动态变量已由调用方处理，path 即为处理后的内容
        let paths: Vec<&str> = path
            .split('\n')
            .map(|p| p.trim())
            .filter(|p| !p.is_empty())
            .collect();

        let valid_paths: Vec<&str> = paths
            .iter()
            .filter(|p| Path::new(p).exists())
            .cloned()
            .collect();

        if !valid_paths.is_empty() {
            if self.copy_files_to_clipboard(&valid_paths) {
                thread::sleep(Duration::from_millis(100));
                self.paste_via_keyboard()?;
                return Ok(());
            }
        }

        Err("文件不存在或无法复制到剪贴板".to_string())
    }

    #[cfg(not(target_os = "windows"))]
    fn output_file(&mut self, path: &str) -> Result<(), String> {
        // 动态变量已由调用方处理，path 即为处理后的内容
        self.type_via_clipboard(path);
    }

    fn output_key(&mut self, key_sequence: &str) -> Result<(), String> {
        self.type_keys(key_sequence)
    }

    /// 打开网页 URL。
    ///
    /// 修复说明（问题16 Windows 命令注入）：
    /// - 旧实现使用 `cmd /c start <url>`，url 来自短语内容（可被云端同步/导入），
    ///   cmd 元字符会被当作命令分隔符，存在命令注入风险。
    /// - 新实现：
    ///   1. 通过 `is_safe_url` 校验协议白名单（仅允许 http/https/mailto）或
    ///      简单 URL（无 shell 元字符），拒绝可疑输入。
    ///   2. 不再走 `cmd /C start`，改用 `explorer`（Windows）/ `open`（macOS）/
    ///      `xdg-open`（Linux）直接启动，避免 shell 解释。
    fn output_webpage(&mut self, url: &str) -> Result<(), String> {
        // 动态变量已由调用方处理，url 即为处理后的内容
        // 若用户输入的 URL 不带协议（如 "example.com"），自动补上 "https://" 前缀
        let url_trimmed = url.trim();
        let url_lower = url_trimmed.to_lowercase();
        let url_to_open = if url_lower.starts_with("http://")
            || url_lower.starts_with("https://")
            || url_lower.starts_with("mailto:")
        {
            url_trimmed.to_string()
        } else if url_trimmed.contains('.') {
            format!("https://{}", url_trimmed)
        } else {
            url_trimmed.to_string()
        };

        if !is_safe_url(&url_to_open) {
            log::warn!(
                "URL 不在白名单或包含可疑字符，拒绝打开: url_length={}",
                url_to_open.chars().count()
            );
            return Err("网址无效或协议不受支持".to_string());
        }

        #[cfg(target_os = "windows")]
        {
            use std::process::Command;
            Command::new("explorer")
                .arg(&url_to_open)
                .creation_flags(0x08000000)
                .spawn().map_err(|e| format!("打开网页失败: {}", e))?;
        }
        #[cfg(target_os = "macos")]
        {
            use std::process::Command;
            Command::new("open").arg(&url_to_open).spawn().map_err(|e| format!("打开网页失败: {}", e))?;
        }
        #[cfg(target_os = "linux")]
        {
            use std::process::Command;
            Command::new("xdg-open").arg(&url_to_open).spawn().map_err(|e| format!("打开网页失败: {}", e))?;
        }
        Ok(())
    }

    fn output_application(&mut self, app_path: &str) -> Result<(), String> {
        // 动态变量已由调用方处理，app_path 即为处理后的内容
        if !Path::new(app_path).exists() {
            log::warn!("应用程序不存在: path_length={}", app_path.chars().count());
            return Err("应用程序不存在".to_string());
        }

        #[cfg(target_os = "windows")]
        {
            use std::process::Command;
            Command::new(app_path)
                .creation_flags(0x08000000)
                .spawn().map_err(|e| format!("启动应用失败: {}", e))?;
        }
        #[cfg(target_os = "macos")]
        {
            use std::process::Command;
            Command::new("open").arg(app_path).spawn().map_err(|e| format!("启动应用失败: {}", e))?;
        }
        #[cfg(target_os = "linux")]
        {
            use std::process::Command;
            Command::new("xdg-open").arg(app_path).spawn().map_err(|e| format!("启动应用失败: {}", e))?;
        }
        Ok(())
    }

    fn type_via_clipboard(&mut self, text: &str) -> Result<(), String> {
        let mut clipboard = Clipboard::new().map_err(|e| format!("无法访问剪贴板: {}", e))?;

        // 修复 H8：先尝试 get_image，再 get_text，避免把图片/文件清空
        let original_clipboard = clipboard::ClipboardBackup::capture(&mut clipboard);

        // Windows 剪贴板是独占资源。输入法、目标应用和安全软件可能短暂持有它，
        // 快速连续点击时使用小幅退避重试，避免把瞬时冲突直接暴露给用户。
        let mut write_succeeded = false;
        for attempt in 0..8 {
            if clipboard.set_text(text).is_ok() {
                write_succeeded = true;
                break;
            }
            thread::sleep(Duration::from_millis(10 * (attempt + 1)));
        }

        if write_succeeded {
            thread::sleep(Duration::from_millis(100));
            let mut actual_text = clipboard.get_text();
            // 回读期间也可能短暂被占用；只对真实的不一致报错。
            for attempt in 0..4 {
                if matches!(&actual_text, Ok(value) if value == text) {
                    break;
                }
                thread::sleep(Duration::from_millis(15 * (attempt + 1)));
                actual_text = clipboard.get_text();
            }
            match actual_text {
                Ok(actual_text) => {
                    if actual_text != text {
                        // 剪贴板回读不一致：其他程序已抢占剪贴板，当前内容非我们设置的文本
                        // 不执行 ctrl+v（会粘贴错误内容），仅恢复原剪贴板并跳过本次输出
                        log::warn!(
                            "Clipboard readback mismatch, skipping output to avoid pasting wrong content"
                        );
                        original_clipboard.restore(&mut clipboard);
                        return Err("剪贴板被其他程序占用，请重试".to_string());
                    }
                }
                Err(e) => {
                    // 修复低优先级 #2：原本静默吞掉错误，改为记录日志便于排查
                    log::warn!("Clipboard readback failed: {:?}", e);
                }
            }

            thread::sleep(Duration::from_millis(200));

            self.type_keys("ctrl+v")?;

            thread::sleep(Duration::from_millis(200));

            // 同线程同步恢复，杜绝后台线程并发访问 Windows 剪贴板。
            original_clipboard.restore(&mut clipboard);
            Ok(())
        } else {
            // 修复低优先级 #2：set_text 失败原本静默返回，添加日志
            Err("写入剪贴板失败".to_string())
        }
    }

    #[cfg(target_os = "windows")]
    fn copy_image_to_clipboard(&mut self, image_path: &str) -> bool {
        if let Ok(img) = image::open(image_path) {
            let rgb_img = img.to_rgb8();
            // 低优先级 #4：create_dib_data 现在从图像本身推导尺寸，不再单独传参
            let dib_data = windows_dib::create_dib_data(&rgb_img);

            unsafe {
                let h_mem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, dib_data.len());
                if h_mem.is_null() {
                    return false;
                }

                let p_mem = GlobalLock(h_mem);
                if p_mem.is_null() {
                    GlobalFree(h_mem);
                    return false;
                }

                ptr::copy_nonoverlapping(dib_data.as_ptr(), p_mem as *mut u8, dib_data.len());
                GlobalUnlock(h_mem);

                if OpenClipboard(ptr::null_mut()) != 0 {
                    EmptyClipboard();
                    let result = SetClipboardData(CF_DIB, h_mem);
                    CloseClipboard();
                    if result.is_null() {
                        GlobalFree(h_mem);
                    }
                    return !result.is_null();
                } else {
                    GlobalFree(h_mem);
                }
            }
        }
        false
    }

    #[cfg(target_os = "windows")]
    fn copy_files_to_clipboard(&mut self, paths: &[&str]) -> bool {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStrExt;

        let mut paths_wide = Vec::new();
        for path in paths {
            let os_path = OsString::from(path);
            paths_wide.extend(os_path.encode_wide());
            paths_wide.push(0);
        }
        paths_wide.push(0);

        let paths_bytes: Vec<u8> = paths_wide.iter().flat_map(|&c| c.to_le_bytes()).collect();

        let offset = 20u32;
        let mut dropfiles_data = Vec::with_capacity(offset as usize + paths_bytes.len());

        dropfiles_data.extend_from_slice(&offset.to_le_bytes());
        dropfiles_data.extend_from_slice(&0i32.to_le_bytes());
        dropfiles_data.extend_from_slice(&0i32.to_le_bytes());
        dropfiles_data.extend_from_slice(&0i32.to_le_bytes());
        dropfiles_data.extend_from_slice(&1i32.to_le_bytes());

        dropfiles_data.extend_from_slice(&paths_bytes);

        unsafe {
            let h_mem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, dropfiles_data.len());
            if h_mem.is_null() {
                return false;
            }

            let p_mem = GlobalLock(h_mem);
            if p_mem.is_null() {
                GlobalFree(h_mem);
                return false;
            }

            ptr::copy_nonoverlapping(dropfiles_data.as_ptr(), p_mem as *mut u8, dropfiles_data.len());
            GlobalUnlock(h_mem);

            if OpenClipboard(ptr::null_mut()) != 0 {
                EmptyClipboard();
                // 低优先级 #3：原魔法数 15 即 CF_HDROP，改用 winapi 常量提升可读性
                let result = SetClipboardData(CF_HDROP, h_mem);
                CloseClipboard();
                if result.is_null() {
                    GlobalFree(h_mem);
                }
                return !result.is_null();
            } else {
                GlobalFree(h_mem);
            }
        }

        false
    }

    #[cfg(target_os = "windows")]
    fn clear_clipboard(&mut self) {
        unsafe {
            if OpenClipboard(ptr::null_mut()) != 0 {
                EmptyClipboard();
                CloseClipboard();
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn clear_clipboard(&mut self) {}

    fn type_keys(&mut self, key_sequence: &str) -> Result<(), String> {
        let enigo = match self.enigo.as_mut() {
            Some(e) => e,
            None => {
                log::warn!(
                    "Enigo 不可用，跳过按键序列: sequence_length={}",
                    key_sequence.chars().count()
                );
                return Err("键盘模拟功能不可用".to_string());
            }
        };
        let keys: Vec<&str> = key_sequence.split('+').collect();
        let mut ctrl_pressed = false;
        let mut shift_pressed = false;
        let mut alt_pressed = false;
        let mut meta_pressed = false;

        for key in keys {
            let key_trimmed = key.trim();
            match key_trimmed.to_lowercase().as_str() {
                "ctrl" | "control" => {
                    if enigo.key(Key::Control, Press).is_ok() {
                        ctrl_pressed = true;
                    }
                }
                "shift" => {
                    if enigo.key(Key::Shift, Press).is_ok() {
                        shift_pressed = true;
                    }
                }
                "alt" => {
                    if enigo.key(Key::Alt, Press).is_ok() {
                        alt_pressed = true;
                    }
                }
                "meta" | "win" | "super" => {
                    if enigo.key(Key::Meta, Press).is_ok() {
                        meta_pressed = true;
                    }
                }
                "enter" | "return" => { let _ = enigo.key(Key::Return, Click); }
                "tab" => { let _ = enigo.key(Key::Tab, Click); }
                "space" => { let _ = enigo.key(Key::Space, Click); }
                "backspace" => { let _ = enigo.key(Key::Backspace, Click); }
                "delete" => { let _ = enigo.key(Key::Delete, Click); }
                "escape" | "esc" => { let _ = enigo.key(Key::Escape, Click); }
                "up" => { let _ = enigo.key(Key::UpArrow, Click); }
                "down" => { let _ = enigo.key(Key::DownArrow, Click); }
                "left" => { let _ = enigo.key(Key::LeftArrow, Click); }
                "right" => { let _ = enigo.key(Key::RightArrow, Click); }
                "f1" => { let _ = enigo.key(Key::F1, Click); }
                "f2" => { let _ = enigo.key(Key::F2, Click); }
                "f3" => { let _ = enigo.key(Key::F3, Click); }
                "f4" => { let _ = enigo.key(Key::F4, Click); }
                "f5" => { let _ = enigo.key(Key::F5, Click); }
                "f6" => { let _ = enigo.key(Key::F6, Click); }
                "f7" => { let _ = enigo.key(Key::F7, Click); }
                "f8" => { let _ = enigo.key(Key::F8, Click); }
                "f9" => { let _ = enigo.key(Key::F9, Click); }
                "f10" => { let _ = enigo.key(Key::F10, Click); }
                "f11" => { let _ = enigo.key(Key::F11, Click); }
                "f12" => { let _ = enigo.key(Key::F12, Click); }
                _ => {
                    if key_trimmed.len() == 1 {
                        if let Some(c) = key_trimmed.chars().next() {
                            let _ = enigo.key(Key::Unicode(c), Click);
                        }
                    }
                }
            }
        }

        // 只释放本次按键序列中按下的修饰键，避免强制释放用户按住的键
        if ctrl_pressed { let _ = enigo.key(Key::Control, Release); }
        if shift_pressed { let _ = enigo.key(Key::Shift, Release); }
        if alt_pressed { let _ = enigo.key(Key::Alt, Release); }
        if meta_pressed { let _ = enigo.key(Key::Meta, Release); }
        Ok(())
    }

    /// 处理动态短语：将 `{{变量}}` 占位符替换为实际内容。
    ///
    /// 实现委托至 `variables` 模块的各子函数，按职责拆分。
    fn process_dynamic_phrase(&mut self, text: &str) -> String {
        let mut result = text.to_string();

        // 短路优化：如果文本不含变量占位符，直接返回，避免 100+ 次无意义的 replace_all 扫描
        if !result.contains("{{") {
            return result;
        }

        let now = chrono::Local::now();

        // 时间日期变量（含 ISO/UTC/RFC2822/HTTP 时间，仅处理一次 — 修复问题41）
        result = variables::process_datetime_vars(result, &now);
        // 日期时间增强变量（带参数）
        result = variables::process_date_advanced_vars(result);
        // 系统信息变量（含网络信息）
        result = variables::process_system_vars(result);
        // 输入与环境变量
        result = variables::process_input_env_vars(result);
        // 随机生成变量
        result = variables::process_random_vars(result);
        // 颜色相关变量
        result = variables::process_color_vars(result);
        // 杂项变量（lorem/counter/select/if/repeat）
        result = variables::process_misc_vars(result, &mut self.counters);
        // 数学计算变量
        result = variables::process_math_vars(result);
        // 编码转换变量
        result = variables::process_encoding_vars(result);
        // 编程开发变量（哈希/JSON/格式化等；不再重复处理 iso_time 等 — 修复问题41）
        result = variables::process_program_vars(result);
        // 人物信息变量
        result = variables::process_person_vars(result, &now);
        // 文本处理变量
        result = variables::process_text_vars(result);

        result
    }

    pub fn process_and_copy_to_clipboard(&mut self, text: &str) -> Result<(), String> {
        let processed = self.process_dynamic_phrase(text);
        use arboard::Clipboard;
        let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
        clipboard.set_text(&processed).map_err(|e| e.to_string())?;
        Ok(())
    }
}

impl Default for TextOutput {
    fn default() -> Self {
        Self::new()
    }
}

/// URL 安全性检查（问题16）。
///
/// 仅允许以下情况：
/// 1. 协议白名单：`http://` / `https://` / `mailto:`（大小写不敏感）
/// 2. 无协议但形如简单 URL（包含点号、不含 shell 元字符与空白）
///
/// 拒绝其他所有输入，避免 `explorer` 误启动或被构造特殊路径触发其他动作。
fn is_safe_url(url: &str) -> bool {
    let url = url.trim();
    if url.is_empty() {
        return false;
    }
    let url_lower = url.to_lowercase();

    // 协议白名单
    if url_lower.starts_with("http://")
        || url_lower.starts_with("https://")
        || url_lower.starts_with("mailto:")
    {
        return true;
    }

    // 显式拒绝其他带协议的 URL（如 javascript:/file:/data:/vbscript:/ftp: 等）
    // 判断依据：含 "://" 或以 "xxx:" 形式开头（且不在白名单中）
    if url_lower.contains("://") || url_lower.contains(':') {
        return false;
    }

    // 无协议：必须不含 shell 元字符与空白，且看起来像 URL（包含点号）
    let dangerous_chars = [
        ' ', '\t', '\n', '\r', '|', '&', ';', '<', '>', '"', '\'', '`', '(', ')', '$', '!', '\\',
        '*', '%', '#', '^',
    ];
    if url.chars().any(|c| dangerous_chars.contains(&c)) {
        return false;
    }
    url.contains('.') && !url.starts_with('.')
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== is_safe_url 协议白名单 ==========

    #[test]
    fn test_is_safe_url_http() {
        assert!(is_safe_url("http://example.com"));
        assert!(is_safe_url("https://example.com"));
        assert!(is_safe_url("mailto:test@example.com"));
    }

    #[test]
    fn test_is_safe_url_protocol_case_insensitive() {
        assert!(is_safe_url("HTTP://example.com"));
        assert!(is_safe_url("HTTPS://example.com"));
        assert!(is_safe_url("Mailto:test@example.com"));
    }

    #[test]
    fn test_is_safe_url_with_path_and_query() {
        assert!(is_safe_url("https://example.com/path/to/resource"));
        assert!(is_safe_url("https://example.com/path?q=1&sort=asc"));
        assert!(is_safe_url("https://example.com/path#anchor"));
    }

    #[test]
    fn test_is_safe_url_with_port() {
        assert!(is_safe_url("http://localhost:8080"));
        assert!(is_safe_url("https://example.com:443/path"));
    }

    // ========== is_safe_url 简单 URL（无协议） ==========

    #[test]
    fn test_is_safe_url_simple_url_with_dot() {
        assert!(is_safe_url("example.com"));
        assert!(is_safe_url("example.com/path"));
        assert!(is_safe_url("sub.example.com"));
    }

    #[test]
    fn test_is_safe_url_rejects_empty_and_whitespace_only() {
        assert!(!is_safe_url(""));
        assert!(!is_safe_url("   "));
        assert!(!is_safe_url("\t"));
        assert!(!is_safe_url("\n"));
    }

    #[test]
    fn test_is_safe_url_trims_whitespace() {
        // 前后空白会被 trim
        assert!(is_safe_url("  https://example.com  "));
        assert!(is_safe_url("\thttps://example.com\n"));
    }

    #[test]
    fn test_is_safe_url_rejects_leading_dot() {
        // "example.com" 通过，但 ".example.com" 应被拒
        assert!(!is_safe_url(".example.com"));
        assert!(!is_safe_url(".hidden"));
    }

    #[test]
    fn test_is_safe_url_rejects_no_dot_no_protocol() {
        // 无协议且无点号的字符串应被拒
        assert!(!is_safe_url("localhost"));
        assert!(!is_safe_url("just-text"));
    }

    // ========== is_safe_url shell 元字符拒绝 ==========

    #[test]
    fn test_is_safe_url_rejects_shell_metacharacters() {
        // 协议白名单优先，因此这些测试需在无协议 URL 上进行
        assert!(!is_safe_url("example.com|whoami"));
        assert!(!is_safe_url("example.com&whoami"));
        assert!(!is_safe_url("example.com;whoami"));
        assert!(!is_safe_url("example.com<foo"));
        assert!(!is_safe_url("example.com>foo"));
        assert!(!is_safe_url("example.com`whoami`"));
        assert!(!is_safe_url("example.com$(whoami)"));
        assert!(!is_safe_url("example.com!cmd"));
        assert!(!is_safe_url("example.com*"));
        assert!(!is_safe_url("example.com%20"));
        assert!(!is_safe_url("example.com#anchor"));
        assert!(!is_safe_url("example.com^cmd"));
    }

    #[test]
    fn test_is_safe_url_rejects_backslash_and_quotes() {
        assert!(!is_safe_url("example.com\\path"));
        assert!(!is_safe_url("example.com\"q\""));
        assert!(!is_safe_url("example.com'q'"));
    }

    #[test]
    fn test_is_safe_url_rejects_parentheses() {
        // 注意：() 是 shell 子shell语法
        assert!(!is_safe_url("example.com(cmd)"));
        assert!(!is_safe_url("example.com/(path)"));
    }

    #[test]
    fn test_is_safe_url_rejects_spaces_in_simple_url() {
        // 无协议 URL 中含空白应被拒
        assert!(!is_safe_url("example.com path"));
        assert!(!is_safe_url("example.com\ttab"));
    }

    // ========== is_safe_url 危险协议 ==========

    #[test]
    fn test_is_safe_url_rejects_dangerous_protocols() {
        // 协议白名单外的不应通过
        assert!(!is_safe_url("javascript:alert(1)"));
        assert!(!is_safe_url("file:///etc/passwd"));
        assert!(!is_safe_url("ftp://example.com"));
        assert!(!is_safe_url("data:text/html,<script>alert(1)</script>"));
        assert!(!is_safe_url("vbscript:msgbox"));
    }

    #[test]
    fn test_is_safe_url_protocol_with_metachar_in_path_still_passes() {
        // 协议白名单优先：有 http/https/mailto 前缀就放行，
        // 即便路径中包含 shell 元字符（因为不再走 cmd，已用 explorer/open/xdg-open 启动）。
        // 这是设计取舍：URL 内的特殊字符是路径的一部分，不会被 shell 解释。
        assert!(is_safe_url("https://example.com/path?q=1&sort=asc"));
        assert!(is_safe_url("http://example.com/path|pipe"));
        assert!(is_safe_url("mailto:test@example.com?subject=hi there"));
    }

    // ========== TextOutput 基本行为 ==========

    #[test]
    fn test_text_output_default_creates_instance() {
        // 仅验证构造不 panic（在无桌面环境的 CI 容器中可能 Enigo 初始化失败）
        let _ = TextOutput::new();
    }

    #[test]
    fn test_text_output_process_dynamic_phrase_short_circuits_no_placeholder() {
        let mut output = TextOutput::new();
        // 不含 {{ 占位符 → 直接返回原文
        let result = output.process_dynamic_phrase("plain text without placeholder");
        assert_eq!(result, "plain text without placeholder");
    }
}
