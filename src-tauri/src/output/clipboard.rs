//! 剪贴板备份与同步恢复辅助逻辑。
//!
//! Windows 剪贴板 API 不由后台线程并发轮询或写回。备份、短语写入和恢复
//! 全部在同一个输出线程完成，避免快速连续输出触发原生堆损坏。

use arboard::{Clipboard, ImageData};
use std::borrow::Cow;

/// 剪贴板备份：保存原剪贴板内容，恢复时按类型写回。
pub enum ClipboardBackup {
    Text(String),
    Image {
        rgba: Vec<u8>,
        width: usize,
        height: usize,
    },
    None,
}

impl ClipboardBackup {
    /// 从当前剪贴板读取一份备份：优先图片，再尝试文本。
    pub fn capture(clipboard: &mut Clipboard) -> Self {
        if let Ok(img) = clipboard.get_image() {
            return ClipboardBackup::Image {
                rgba: img.bytes.to_vec(),
                width: img.width,
                height: img.height,
            };
        }
        match clipboard.get_text() {
            Ok(text) => ClipboardBackup::Text(text),
            Err(_) => ClipboardBackup::None,
        }
    }

    /// 在当前输出线程中恢复备份，不启动后台任务。
    pub fn restore(&self, clipboard: &mut Clipboard) {
        match self {
            ClipboardBackup::Text(text) => {
                let _ = clipboard.set_text(text);
            }
            ClipboardBackup::Image { rgba, width, height } => {
                let image = ImageData {
                    width: *width,
                    height: *height,
                    bytes: Cow::from(rgba.as_slice()),
                };
                let _ = clipboard.set_image(image);
            }
            ClipboardBackup::None => {
                let _ = clipboard.clear();
            }
        }
    }
}
