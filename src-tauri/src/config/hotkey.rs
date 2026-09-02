/// 标准化快捷键字符串格式
/// 将快捷键转换为统一格式：修饰键按固定顺序排列，主键在最后
/// 例如: "Alt+Shift+Space" -> "alt+shift+space"
/// 处理 Tauri 返回的格式如 "KeyZ" -> "z"
pub fn normalize_hotkey(hotkey: &str) -> String {
    let hotkey_lower = hotkey.to_lowercase().replace(' ', "");

    // 分割快捷键
    let parts: Vec<&str> = hotkey_lower.split('+').collect();
    if parts.is_empty() {
        return hotkey_lower;
    }

    // 定义修饰键的优先顺序
    let modifier_order = ["ctrl", "control", "alt", "shift", "super", "meta", "cmd", "command"];

    // 分离修饰键和主键
    let mut modifiers: Vec<&str> = Vec::new();
    let mut main_key: Option<String> = None;

    for part in &parts {
        // 统一修饰键名称
        let normalized_part = match *part {
            "control" => "ctrl",
            "meta" => "super",
            "cmd" | "command" => "super",
            _ => part
        };

        if modifier_order.contains(&normalized_part) {
            modifiers.push(normalized_part);
        } else {
            // 处理 Tauri 返回的特殊格式
            let normalized_key = if normalized_part.starts_with("key") {
                // KeyZ -> z
                normalized_part.strip_prefix("key").unwrap_or(normalized_part).to_string()
            } else if normalized_part.starts_with("digit") {
                // Digit0 -> 0
                normalized_part.strip_prefix("digit").unwrap_or(normalized_part).to_string()
            } else {
                normalized_part.to_string()
            };
            main_key = Some(normalized_key);
        }
    }

    // 按优先顺序排序修饰键
    modifiers.sort_by_key(|m| {
        modifier_order.iter().position(|&x| x == *m).unwrap_or(999)
    });

    // 构建结果
    let mut result = String::new();
    for modifier in modifiers {
        if !result.is_empty() {
            result.push('+');
        }
        result.push_str(modifier);
    }

    if let Some(key) = main_key {
        if !result.is_empty() {
            result.push('+');
        }
        result.push_str(&key);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_hotkey_lowercase_conversion() {
        assert_eq!(normalize_hotkey("Ctrl+Alt+Z"), "ctrl+alt+z");
        assert_eq!(normalize_hotkey("CTRL+ALT+Z"), "ctrl+alt+z");
    }

    #[test]
    fn test_normalize_hotkey_already_normalized() {
        assert_eq!(normalize_hotkey("ctrl+alt+z"), "ctrl+alt+z");
    }

    #[test]
    fn test_normalize_hotkey_remove_spaces() {
        assert_eq!(normalize_hotkey("Ctrl + Shift + A"), "ctrl+shift+a");
        assert_eq!(normalize_hotkey(" ctrl + a "), "ctrl+a");
    }

    #[test]
    fn test_normalize_hotkey_order_normalization() {
        // 修饰键顺序应被归一化为 ctrl, alt, shift, super
        assert_eq!(normalize_hotkey("Shift+Ctrl+A"), "ctrl+shift+a");
        assert_eq!(normalize_hotkey("Alt+Ctrl+Z"), "ctrl+alt+z");
        assert_eq!(normalize_hotkey("Shift+Alt+Ctrl+Z"), "ctrl+alt+shift+z");
    }

    #[test]
    fn test_normalize_hotkey_control_alias() {
        assert_eq!(normalize_hotkey("Control+Alt+Z"), "ctrl+alt+z");
    }

    #[test]
    fn test_normalize_hotkey_super_aliases() {
        assert_eq!(normalize_hotkey("Cmd+A"), "super+a");
        assert_eq!(normalize_hotkey("Command+A"), "super+a");
        assert_eq!(normalize_hotkey("Meta+A"), "super+a");
    }

    #[test]
    fn test_normalize_hotkey_key_prefix() {
        // Tauri 返回的 KeyZ 格式应被转换为 z
        assert_eq!(normalize_hotkey("Ctrl+KeyZ"), "ctrl+z");
        assert_eq!(normalize_hotkey("KeyZ"), "z");
        assert_eq!(normalize_hotkey("KeyA"), "a");
    }

    #[test]
    fn test_normalize_hotkey_digit_prefix() {
        assert_eq!(normalize_hotkey("Ctrl+Digit5"), "ctrl+5");
        assert_eq!(normalize_hotkey("Digit0"), "0");
    }

    #[test]
    fn test_normalize_hotkey_single_key() {
        assert_eq!(normalize_hotkey("space"), "space");
        assert_eq!(normalize_hotkey("f1"), "f1");
    }

    #[test]
    fn test_normalize_hotkey_dedup_after_alias() {
        // control 与 ctrl 归一化后均为 ctrl，应都出现在结果中
        assert_eq!(normalize_hotkey("Control+Ctrl+A"), "ctrl+ctrl+a");
    }
}
