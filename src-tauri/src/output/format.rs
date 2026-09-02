//! 纯函数辅助集：数学表达式求值、日期处理、颜色解析与变换、数字/货币/文件大小格式化等。
//!
//! 这些函数不依赖任何外部可变状态，便于单元测试与跨模块复用。

use chrono::{Datelike, Duration as ChronoDuration};

// ========== MAC 地址 ==========

/// 获取 MAC 地址
pub fn get_mac_address() -> Option<String> {
    let interfaces = mac_address::get_mac_address();

    match interfaces {
        Ok(Some(mac)) => Some(format!(
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            mac.bytes()[0],
            mac.bytes()[1],
            mac.bytes()[2],
            mac.bytes()[3],
            mac.bytes()[4],
            mac.bytes()[5]
        )),
        _ => {
            // 备用方案：尝试从网络接口获取
            #[cfg(target_os = "windows")]
            {
                use std::process::Command;
                let output = Command::new("getmac")
                    .arg("/fo")
                    .arg("csv")
                    .arg("/nh")
                    .output()
                    .ok()?;
                let stdout = String::from_utf8_lossy(&output.stdout);
                let first_mac = stdout.lines().next()?;
                let mac = first_mac
                    .trim_matches('"')
                    .split(',')
                    .next()?
                    .trim_matches('"');
                if mac.contains('-') {
                    Some(mac.replace('-', ":"))
                } else {
                    Some(mac.to_string())
                }
            }
            #[cfg(not(target_os = "windows"))]
            {
                None
            }
        }
    }
}

// ========== 数学表达式求值（递归下降解析器） ==========

/// 简单的数学表达式计算器
/// 支持 +, -, *, /, %, () 运算符
///
/// 修复低优先级 #15：原递归下降解析器在处理深嵌套括号时可能栈溢出
/// （如 `(((((((...)))))))` 嵌套上千层）。现引入深度计数器，超过
/// `MAX_PARSE_DEPTH` 时返回错误而非崩溃。
pub fn evaluate_math_expression(expr: &str) -> String {
    let expr = expr.trim();

    // 移除空格
    let expr: String = expr.chars().filter(|c| !c.is_whitespace()).collect();

    match parse_expression(&expr, 0) {
        Ok((result, remaining)) => {
            if remaining.is_empty() {
                if result.fract() == 0.0 {
                    format!("{}", result as i64)
                } else {
                    format!("{:.6}", result)
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                }
            } else {
                format!("[错误: 未解析的内容: {}]", remaining)
            }
        }
        Err(e) => format!("[错误: {}]", e),
    }
}

/// 最大解析深度，防止深嵌套括号导致栈溢出。
/// 256 层嵌套足以覆盖所有合理表达式，超过则视为恶意输入。
const MAX_PARSE_DEPTH: usize = 256;

/// 解析表达式（处理加减法）
fn parse_expression(expr: &str, depth: usize) -> Result<(f64, &str), String> {
    if depth > MAX_PARSE_DEPTH {
        return Err("表达式嵌套过深".to_string());
    }
    let (mut result, mut remaining) = parse_term(expr, depth)?;

    while !remaining.is_empty() {
        let op = remaining.chars().next().unwrap();
        if op == '+' || op == '-' {
            remaining = &remaining[1..];
            let (term, new_remaining) = parse_term(remaining, depth)?;
            remaining = new_remaining;

            if op == '+' {
                result += term;
            } else {
                result -= term;
            }
        } else {
            break;
        }
    }

    Ok((result, remaining))
}

/// 解析项（处理乘除法和取模）
fn parse_term(expr: &str, depth: usize) -> Result<(f64, &str), String> {
    if depth > MAX_PARSE_DEPTH {
        return Err("表达式嵌套过深".to_string());
    }
    let (mut result, mut remaining) = parse_factor(expr, depth)?;

    while !remaining.is_empty() {
        let op = remaining.chars().next().unwrap();
        if op == '*' || op == '/' || op == '%' {
            remaining = &remaining[1..];
            let (factor, new_remaining) = parse_factor(remaining, depth)?;
            remaining = new_remaining;

            if op == '*' {
                result *= factor;
            } else if op == '/' {
                if factor == 0.0 {
                    return Err("除数不能为零".to_string());
                }
                result /= factor;
            } else {
                if factor == 0.0 {
                    return Err("取模的除数不能为零".to_string());
                }
                result %= factor;
            }
        } else {
            break;
        }
    }

    Ok((result, remaining))
}

/// 解析因子（处理数字和括号）
fn parse_factor(expr: &str, depth: usize) -> Result<(f64, &str), String> {
    if depth > MAX_PARSE_DEPTH {
        return Err("表达式嵌套过深".to_string());
    }
    let expr = expr.trim_start();

    if expr.is_empty() {
        return Err("表达式为空".to_string());
    }

    // 处理负号
    if expr.starts_with('-') {
        let (factor, remaining) = parse_factor(&expr[1..], depth + 1)?;
        return Ok((-factor, remaining));
    }

    // 处理正号
    if expr.starts_with('+') {
        return parse_factor(&expr[1..], depth + 1);
    }

    // 处理括号
    if expr.starts_with('(') {
        let (result, remaining) = parse_expression(&expr[1..], depth + 1)?;
        if !remaining.starts_with(')') {
            return Err("缺少右括号".to_string());
        }
        return Ok((result, &remaining[1..]));
    }

    // 解析数字
    let mut end = 0;
    let mut has_dot = false;

    for (i, c) in expr.chars().enumerate() {
        if c.is_ascii_digit() {
            end = i + 1;
        } else if c == '.' && !has_dot {
            has_dot = true;
            end = i + 1;
        } else {
            break;
        }
    }

    if end == 0 {
        return Err(format!("无法解析数字: {}", expr));
    }

    let num_str = &expr[..end];
    let num: f64 = num_str.parse().map_err(|e| format!("无效数字: {}", e))?;

    Ok((num, &expr[end..]))
}

// ========== 数字格式化 ==========

/// 格式化数字，如果是整数则不显示小数点
pub fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < i64::MAX as f64 {
        format!("{}", value as i64)
    } else {
        format!("{:.6}", value)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

/// 格式化数字（带格式参数）
/// 支持格式: "0" - 整数, "0.00" - 两位小数, "," - 千分位
pub fn format_number_with_format(num: f64, format: &str) -> String {
    if format.contains(',') {
        // 千分位格式
        let decimals = if format.contains('.') {
            format.split('.').last().unwrap_or("").len()
        } else {
            0
        };
        let int_part = num.abs().floor() as i64;
        let formatted_int = format_with_thousands_separator(int_part);
        if decimals > 0 {
            let decimal_part = format!("{:.*}", decimals, num.fract());
            let decimal_str = decimal_part.split('.').last().unwrap_or("");
            if num < 0.0 {
                format!("-{}.{}", formatted_int, decimal_str)
            } else {
                format!("{}.{}", formatted_int, decimal_str)
            }
        } else if num < 0.0 {
            format!("-{}", formatted_int)
        } else {
            formatted_int
        }
    } else if format.starts_with("0.") {
        // 小数格式
        let decimals = format.trim_start_matches("0.").len();
        format!("{:.*}", decimals, num)
    } else {
        // 默认整数格式
        num.round().to_string()
    }
}

/// 数字添加千分位分隔符
pub fn format_with_thousands_separator(n: i64) -> String {
    let s = n.to_string();
    let chars: Vec<char> = s.chars().collect();
    let mut result = String::new();
    let len = chars.len();
    for (i, c) in chars.iter().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            result.push(',');
        }
        result.push(*c);
    }
    result
}

/// 格式化货币
pub fn format_currency(num: f64, currency: &str) -> String {
    let symbol = match currency.to_uppercase().as_str() {
        "CNY" | "RMB" | "YUAN" => "¥",
        "USD" | "DOLLAR" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "JPY" | "YEN" => "¥",
        "KRW" => "₩",
        "RUB" => "₽",
        "INR" => "₹",
        _ => currency,
    };
    let int_part = num.abs().floor() as i64;
    let formatted_int = format_with_thousands_separator(int_part);
    let decimal_str = format!("{:.2}", num.fract());
    let decimal_part = decimal_str.split('.').last().unwrap_or("00");
    if num < 0.0 {
        format!("-{}{}.{}", symbol, formatted_int, decimal_part)
    } else {
        format!("{}{}.{}", symbol, formatted_int, decimal_part)
    }
}

/// 格式化文件大小
pub fn format_filesize(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if size.fract() == 0.0 {
        format!("{} {}", size as u64, UNITS[unit_index])
    } else {
        format!("{:.2} {}", size, UNITS[unit_index])
    }
}

// ========== 日期时间增强辅助函数 ==========

/// 格式化相对时间（如"3分钟前"）
pub fn format_relative_time(_now: chrono::DateTime<chrono::Local>) -> String {
    // 这里简单返回"刚刚"，实际应用中可以更复杂
    "刚刚".to_string()
}

/// 解析日期字符串并添加/减少天数
pub fn parse_date_and_add(date_str: &str, days_str: &str, is_add: bool) -> Result<String, String> {
    // 支持的日期格式：YYYY-MM-DD, now, today, tomorrow, yesterday
    let date = if date_str == "now" || date_str == "today" {
        chrono::Local::now().date_naive()
    } else if date_str == "tomorrow" {
        (chrono::Local::now() + ChronoDuration::days(1)).date_naive()
    } else if date_str == "yesterday" {
        (chrono::Local::now() - ChronoDuration::days(1)).date_naive()
    } else {
        chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
            .map_err(|e| format!("日期格式错误: {}", e))?
    };

    let days: i64 = days_str.parse().map_err(|e| format!("天数格式错误: {}", e))?;

    let result_date = if is_add {
        date + ChronoDuration::days(days)
    } else {
        date - ChronoDuration::days(days)
    };

    Ok(result_date.format("%Y-%m-%d").to_string())
}

/// 计算两个日期之间的天数差
pub fn calculate_date_diff(date1_str: &str, date2_str: &str) -> Result<i64, String> {
    let parse_date = |date_str: &str| -> Result<chrono::NaiveDate, String> {
        if date_str == "now" || date_str == "today" {
            Ok(chrono::Local::now().date_naive())
        } else {
            chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
                .map_err(|e| format!("日期格式错误: {}", e))
        }
    };

    let date1 = parse_date(date1_str)?;
    let date2 = parse_date(date2_str)?;

    let diff = (date2 - date1).num_days();
    Ok(diff)
}

/// 格式化日期
pub fn format_date(date_str: &str, format_str: &str) -> Result<String, String> {
    let date = if date_str == "now" || date_str == "today" {
        chrono::Local::now().date_naive()
    } else {
        chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
            .map_err(|e| format!("日期格式错误: {}", e))?
    };

    Ok(date.format(format_str).to_string())
}

/// 判断是否为周末
pub fn is_weekend(date_str: &str) -> Result<bool, String> {
    let date = if date_str == "now" || date_str == "today" {
        chrono::Local::now().date_naive()
    } else {
        chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
            .map_err(|e| format!("日期格式错误: {}", e))?
    };

    let weekday = date.weekday();
    Ok(weekday == chrono::Weekday::Sat || weekday == chrono::Weekday::Sun)
}

/// 计算倒计时
pub fn calculate_countdown(target_date_str: &str) -> Result<String, String> {
    let target_date = if target_date_str == "now" || target_date_str == "today" {
        chrono::Local::now().date_naive()
    } else {
        chrono::NaiveDate::parse_from_str(target_date_str, "%Y-%m-%d")
            .map_err(|e| format!("日期格式错误: {}", e))?
    };

    let now = chrono::Local::now().date_naive();
    let diff = (target_date - now).num_days();

    if diff > 0 {
        Ok(format!("还有 {} 天", diff))
    } else if diff == 0 {
        Ok("就是今天".to_string())
    } else {
        Ok(format!("已过去 {} 天", -diff))
    }
}

/// 格式化时长（秒数转换为可读格式）
pub fn format_duration(seconds_str: &str) -> Result<String, String> {
    let total_seconds: i64 = seconds_str.parse().map_err(|e| format!("秒数格式错误: {}", e))?;

    if total_seconds < 0 {
        return Err("秒数不能为负数".to_string());
    }

    let days = total_seconds / 86400;
    let hours = (total_seconds % 86400) / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;

    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{}天", days));
    }
    if hours > 0 {
        parts.push(format!("{}小时", hours));
    }
    if minutes > 0 {
        parts.push(format!("{}分钟", minutes));
    }
    if seconds > 0 || parts.is_empty() {
        parts.push(format!("{}秒", seconds));
    }

    Ok(parts.join(""))
}

// ========== 数学辅助 ==========

/// 计算最大公约数
pub fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// 计算最小公倍数
pub fn lcm(a: i64, b: i64) -> i64 {
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd(a, b)) * b
    }
}

/// 计算阶乘
/// 限制 n <= 20 以避免 u64 溢出（20! = 2432902008176640000，21! 将溢出）
pub fn factorial(n: u64) -> u64 {
    if n > 20 {
        log::warn!(
            "factorial input too large, clamping to 0: input_type=integer, digit_length={}",
            n.to_string().chars().count()
        );
        return 0;
    }
    let mut result: u64 = 1;
    for i in 2..=n {
        match result.checked_mul(i) {
            Some(v) => result = v,
            None => {
                log::warn!("factorial overflow at i={}", i);
                return 0;
            }
        }
    }
    result
}

/// 判断是否为质数
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }

    let sqrt_n = (n as f64).sqrt() as u64;
    for i in (3..=sqrt_n).step_by(2) {
        if n % i == 0 {
            return false;
        }
    }
    true
}

// ========== 颜色辅助 ==========

/// 解析十六进制颜色为 RGB
fn parse_hex_color(hex: &str) -> Result<(u8, u8, u8), String> {
    let hex = hex.trim().trim_start_matches('#');
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| "无效的十六进制颜色".to_string())?;
        let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| "无效的十六进制颜色".to_string())?;
        let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| "无效的十六进制颜色".to_string())?;
        Ok((r, g, b))
    } else if hex.len() == 3 {
        let r = u8::from_str_radix(&hex[0..1].repeat(2), 16)
            .map_err(|_| "无效的十六进制颜色".to_string())?;
        let g = u8::from_str_radix(&hex[1..2].repeat(2), 16)
            .map_err(|_| "无效的十六进制颜色".to_string())?;
        let b = u8::from_str_radix(&hex[2..3].repeat(2), 16)
            .map_err(|_| "无效的十六进制颜色".to_string())?;
        Ok((r, g, b))
    } else {
        Err("十六进制颜色长度必须为3或6位".to_string())
    }
}

/// 解析 RGB 颜色字符串
fn parse_rgb_color(rgb: &str) -> Result<(u8, u8, u8), String> {
    let rgb = rgb.trim();
    // 移除 rgb() 包装
    let rgb = rgb.trim_start_matches("rgb(").trim_end_matches(')');
    let parts: Vec<&str> = rgb.split(',').map(|s| s.trim()).collect();

    if parts.len() != 3 {
        return Err("RGB颜色格式错误，应为 R, G, B".to_string());
    }

    let r: u8 = parts[0].parse().map_err(|_| "无效的R值".to_string())?;
    let g: u8 = parts[1].parse().map_err(|_| "无效的G值".to_string())?;
    let b: u8 = parts[2].parse().map_err(|_| "无效的B值".to_string())?;

    Ok((r, g, b))
}

/// 解析颜色（支持 hex 和 rgb 格式）
fn parse_color(color: &str) -> Result<(u8, u8, u8), String> {
    let color = color.trim();

    if color.starts_with('#')
        || (color.len() == 6 || color.len() == 3) && color.chars().all(|c| c.is_ascii_hexdigit())
    {
        parse_hex_color(color)
    } else if color.starts_with("rgb(") {
        parse_rgb_color(color)
    } else {
        Err("不支持的颜色格式，请使用 #RRGGBB 或 rgb(R, G, B)".to_string())
    }
}

/// 将颜色变亮
pub fn lighten_color(color: &str, ratio: f64) -> Result<String, String> {
    let (r, g, b) = parse_color(color)?;

    let factor = ratio / 100.0;

    let r_new = (r as f64 + (255.0 - r as f64) * factor).min(255.0) as u8;
    let g_new = (g as f64 + (255.0 - g as f64) * factor).min(255.0) as u8;
    let b_new = (b as f64 + (255.0 - b as f64) * factor).min(255.0) as u8;

    Ok(format!("#{:02x}{:02x}{:02x}", r_new, g_new, b_new))
}

/// 将颜色变暗
pub fn darken_color(color: &str, ratio: f64) -> Result<String, String> {
    let (r, g, b) = parse_color(color)?;

    let factor = ratio / 100.0;

    let r_new = (r as f64 * (1.0 - factor)).max(0.0) as u8;
    let g_new = (g as f64 * (1.0 - factor)).max(0.0) as u8;
    let b_new = (b as f64 * (1.0 - factor)).max(0.0) as u8;

    Ok(format!("#{:02x}{:02x}{:02x}", r_new, g_new, b_new))
}

// ========== 星座索引 ==========

/// 根据月份和日期获取星座索引
pub fn get_zodiac_index(month: usize, day: usize) -> usize {
    match month {
        1 => if day <= 19 { 0 } else { 1 },
        2 => if day <= 18 { 1 } else { 2 },
        3 => if day <= 20 { 2 } else { 3 },
        4 => if day <= 19 { 3 } else { 4 },
        5 => if day <= 20 { 4 } else { 5 },
        6 => if day <= 21 { 5 } else { 6 },
        7 => if day <= 22 { 6 } else { 7 },
        8 => if day <= 22 { 7 } else { 8 },
        9 => if day <= 22 { 8 } else { 9 },
        10 => if day <= 23 { 9 } else { 10 },
        11 => if day <= 22 { 10 } else { 11 },
        12 => if day <= 21 { 11 } else { 0 },
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== 数学表达式求值测试 ==========

    #[test]
    fn test_evaluate_basic_addition() {
        assert_eq!(evaluate_math_expression("1+2"), "3");
        assert_eq!(evaluate_math_expression("10+20"), "30");
    }

    #[test]
    fn test_evaluate_operator_precedence() {
        assert_eq!(evaluate_math_expression("1+2*3"), "7");
        assert_eq!(evaluate_math_expression("2*3+1"), "7");
        assert_eq!(evaluate_math_expression("2+3*4"), "14");
    }

    #[test]
    fn test_evaluate_parentheses() {
        assert_eq!(evaluate_math_expression("(1+2)*3"), "9");
        assert_eq!(evaluate_math_expression("((2+3))"), "5");
        assert_eq!(evaluate_math_expression("(2+3)*(4-1)"), "15");
    }

    #[test]
    fn test_evaluate_decimal() {
        assert_eq!(evaluate_math_expression("10/4"), "2.5");
        assert_eq!(evaluate_math_expression("2.5+1.5"), "4");
        assert_eq!(evaluate_math_expression("1.5*2"), "3");
    }

    #[test]
    fn test_evaluate_negative() {
        assert_eq!(evaluate_math_expression("-5+3"), "-2");
        assert_eq!(evaluate_math_expression("3-5"), "-2");
        assert_eq!(evaluate_math_expression("-2*-3"), "6");
    }

    #[test]
    fn test_evaluate_modulo() {
        assert_eq!(evaluate_math_expression("10%3"), "1");
        assert_eq!(evaluate_math_expression("10%4"), "2");
    }

    #[test]
    fn test_evaluate_modulo_by_zero() {
        assert_eq!(evaluate_math_expression("10%0"), "[错误: 取模的除数不能为零]");
    }

    #[test]
    fn test_evaluate_divide_by_zero() {
        assert_eq!(evaluate_math_expression("1/0"), "[错误: 除数不能为零]");
    }

    #[test]
    fn test_evaluate_with_spaces() {
        assert_eq!(evaluate_math_expression(" 1 + 2 "), "3");
        assert_eq!(evaluate_math_expression("1 + 2 * 3"), "7");
    }

    #[test]
    fn test_evaluate_chained_division() {
        assert_eq!(evaluate_math_expression("100/10/2"), "5");
    }

    #[test]
    fn test_evaluate_invalid_input() {
        let result = evaluate_math_expression("abc");
        assert!(result.starts_with("[错误"));
    }

    #[test]
    fn test_evaluate_empty_input() {
        assert_eq!(evaluate_math_expression(""), "[错误: 表达式为空]");
    }

    #[test]
    fn test_evaluate_missing_right_paren() {
        let result = evaluate_math_expression("(1+2");
        assert!(result.starts_with("[错误"));
    }

    // ----- parse_expression / parse_term / parse_factor -----
    // 注意：解析函数现在接收 depth 参数（用于防止深嵌套栈溢出），测试传 0。

    #[test]
    fn test_parse_expression_addition() {
        assert_eq!(parse_expression("1+2", 0), Ok((3.0, "")));
    }

    #[test]
    fn test_parse_expression_single_term() {
        assert_eq!(parse_expression("5", 0), Ok((5.0, "")));
    }

    #[test]
    fn test_parse_term_multiplication() {
        assert_eq!(parse_term("2*3", 0), Ok((6.0, "")));
    }

    #[test]
    fn test_parse_term_division_by_zero() {
        assert!(parse_term("1/0", 0).is_err());
    }

    #[test]
    fn test_parse_factor_number() {
        assert_eq!(parse_factor("5", 0), Ok((5.0, "")));
    }

    #[test]
    fn test_parse_factor_decimal() {
        assert_eq!(parse_factor("3.14", 0), Ok((3.14, "")));
    }

    #[test]
    fn test_parse_factor_negative() {
        assert_eq!(parse_factor("-5", 0), Ok((-5.0, "")));
    }

    #[test]
    fn test_parse_factor_parentheses() {
        assert_eq!(parse_factor("(1+2)", 0), Ok((3.0, "")));
    }

    #[test]
    fn test_parse_factor_positive_sign() {
        assert_eq!(parse_factor("+5", 0), Ok((5.0, "")));
    }

    #[test]
    fn test_parse_factor_empty() {
        assert!(parse_factor("", 0).is_err());
    }

    #[test]
    fn test_parse_factor_invalid() {
        assert!(parse_factor("abc", 0).is_err());
    }

    // ========== 数字格式化测试 ==========

    #[test]
    fn test_format_number_integer() {
        assert_eq!(format_number(3.0), "3");
        assert_eq!(format_number(-5.0), "-5");
        assert_eq!(format_number(0.0), "0");
    }

    #[test]
    fn test_format_number_decimal() {
        assert_eq!(format_number(2.5), "2.5");
        assert_eq!(format_number(3.14), "3.14");
    }

    #[test]
    fn test_format_with_thousands_separator() {
        assert_eq!(format_with_thousands_separator(0), "0");
        assert_eq!(format_with_thousands_separator(999), "999");
        assert_eq!(format_with_thousands_separator(1000), "1,000");
        assert_eq!(format_with_thousands_separator(1234567), "1,234,567");
    }

    #[test]
    fn test_format_number_with_format_decimal() {
        assert_eq!(format_number_with_format(1234.5, "0.00"), "1234.50");
        assert_eq!(format_number_with_format(3.14159, "0.00"), "3.14");
    }

    #[test]
    fn test_format_number_with_format_thousands() {
        assert_eq!(format_number_with_format(1234567.0, ","), "1,234,567");
        assert_eq!(format_number_with_format(1234.5, ",0.00"), "1,234.50");
    }

    #[test]
    fn test_format_number_with_format_integer() {
        assert_eq!(format_number_with_format(1234.5, "0"), "1235");
    }

    #[test]
    fn test_format_currency_cny() {
        assert_eq!(format_currency(1234.5, "CNY"), "¥1,234.50");
        assert_eq!(format_currency(0.0, "RMB"), "¥0.00");
    }

    #[test]
    fn test_format_currency_usd() {
        assert_eq!(format_currency(1234.5, "USD"), "$1,234.50");
        assert_eq!(format_currency(-1234.5, "USD"), "-$1,234.50");
    }

    #[test]
    fn test_format_currency_other_symbols() {
        assert_eq!(format_currency(99.99, "GBP"), "£99.99");
        assert_eq!(format_currency(1000000.0, "JPY"), "¥1,000,000.00");
        assert_eq!(format_currency(100.0, "EUR"), "€100.00");
    }

    #[test]
    fn test_format_currency_unknown_uses_code_as_symbol() {
        assert_eq!(format_currency(100.0, "XYZ"), "XYZ100.00");
    }

    #[test]
    fn test_format_filesize_bytes() {
        assert_eq!(format_filesize(0), "0 B");
        assert_eq!(format_filesize(1023), "1023 B");
    }

    #[test]
    fn test_format_filesize_kb() {
        assert_eq!(format_filesize(1024), "1 KB");
        assert_eq!(format_filesize(1536), "1.50 KB");
    }

    #[test]
    fn test_format_filesize_mb_gb() {
        assert_eq!(format_filesize(1048576), "1 MB");
        assert_eq!(format_filesize(1073741824), "1 GB");
    }

    // ========== 日期处理测试 ==========

    #[test]
    fn test_parse_date_and_add_days() {
        assert_eq!(
            parse_date_and_add("2024-01-01", "30", true),
            Ok("2024-01-31".to_string())
        );
        assert_eq!(
            parse_date_and_add("2024-01-01", "1", true),
            Ok("2024-01-02".to_string())
        );
    }

    #[test]
    fn test_parse_date_and_subtract_days() {
        assert_eq!(
            parse_date_and_add("2024-01-01", "30", false),
            Ok("2023-12-02".to_string())
        );
        assert_eq!(
            parse_date_and_add("2024-01-01", "1", false),
            Ok("2023-12-31".to_string())
        );
    }

    #[test]
    fn test_parse_date_and_add_cross_year() {
        assert_eq!(
            parse_date_and_add("2024-12-31", "1", true),
            Ok("2025-01-01".to_string())
        );
    }

    #[test]
    fn test_parse_date_and_add_leap_year() {
        assert_eq!(
            parse_date_and_add("2024-02-28", "1", true),
            Ok("2024-02-29".to_string())
        );
        assert_eq!(
            parse_date_and_add("2023-02-28", "1", true),
            Ok("2023-03-01".to_string())
        );
    }

    #[test]
    fn test_parse_date_and_add_invalid() {
        assert!(parse_date_and_add("invalid", "1", true).is_err());
        assert!(parse_date_and_add("2024-01-01", "abc", true).is_err());
    }

    #[test]
    fn test_calculate_date_diff_basic() {
        assert_eq!(calculate_date_diff("2024-01-01", "2024-01-31"), Ok(30));
        assert_eq!(calculate_date_diff("2024-01-31", "2024-01-01"), Ok(-30));
        assert_eq!(calculate_date_diff("2024-01-01", "2024-01-01"), Ok(0));
    }

    #[test]
    fn test_calculate_date_diff_full_year() {
        // 2024 是闰年，从 1 月 1 日到 12 月 31 日共 365 天
        assert_eq!(calculate_date_diff("2024-01-01", "2024-12-31"), Ok(365));
    }

    #[test]
    fn test_calculate_date_diff_invalid() {
        assert!(calculate_date_diff("invalid", "2024-01-01").is_err());
    }

    #[test]
    fn test_format_date_iso() {
        assert_eq!(
            format_date("2024-03-15", "%Y-%m-%d"),
            Ok("2024-03-15".to_string())
        );
    }

    #[test]
    fn test_format_date_custom_format() {
        assert_eq!(
            format_date("2024-03-15", "%Y/%m/%d"),
            Ok("2024/03/15".to_string())
        );
        assert_eq!(
            format_date("2024-03-15", "%Y年%m月%d日"),
            Ok("2024年03月15日".to_string())
        );
    }

    #[test]
    fn test_format_date_invalid() {
        assert!(format_date("invalid", "%Y-%m-%d").is_err());
    }

    #[test]
    fn test_is_weekend_saturday() {
        // 2024-01-06 是星期六
        assert_eq!(is_weekend("2024-01-06"), Ok(true));
    }

    #[test]
    fn test_is_weekend_sunday() {
        // 2024-01-07 是星期日
        assert_eq!(is_weekend("2024-01-07"), Ok(true));
    }

    #[test]
    fn test_is_weekend_weekday() {
        // 2024-01-08 是星期一，2024-01-12 是星期五
        assert_eq!(is_weekend("2024-01-08"), Ok(false));
        assert_eq!(is_weekend("2024-01-12"), Ok(false));
    }

    #[test]
    fn test_is_weekend_invalid() {
        assert!(is_weekend("invalid").is_err());
    }

    #[test]
    fn test_calculate_countdown_invalid() {
        assert!(calculate_countdown("invalid").is_err());
    }

    #[test]
    fn test_format_duration_zero() {
        assert_eq!(format_duration("0"), Ok("0秒".to_string()));
    }

    #[test]
    fn test_format_duration_minute() {
        assert_eq!(format_duration("60"), Ok("1分钟".to_string()));
    }

    #[test]
    fn test_format_duration_hour() {
        assert_eq!(format_duration("3600"), Ok("1小时".to_string()));
    }

    #[test]
    fn test_format_duration_day() {
        assert_eq!(format_duration("86400"), Ok("1天".to_string()));
    }

    #[test]
    fn test_format_duration_complex() {
        assert_eq!(format_duration("90061"), Ok("1天1小时1分钟1秒".to_string()));
    }

    #[test]
    fn test_format_duration_negative() {
        assert!(format_duration("-1").is_err());
    }

    #[test]
    fn test_format_duration_invalid() {
        assert!(format_duration("abc").is_err());
    }

    #[test]
    fn test_format_relative_time() {
        assert_eq!(format_relative_time(chrono::Local::now()), "刚刚");
    }

    // ========== 数学辅助函数测试 ==========

    #[test]
    fn test_gcd() {
        assert_eq!(gcd(12, 8), 4);
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(5, 0), 5);
        assert_eq!(gcd(17, 13), 1);
        assert_eq!(gcd(100, 50), 50);
    }

    #[test]
    fn test_lcm() {
        assert_eq!(lcm(4, 6), 12);
        assert_eq!(lcm(0, 5), 0);
        assert_eq!(lcm(5, 7), 35);
        assert_eq!(lcm(12, 18), 36);
    }

    #[test]
    fn test_factorial_basic() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(1), 1);
        assert_eq!(factorial(5), 120);
        assert_eq!(factorial(10), 3628800);
        assert_eq!(factorial(20), 2432902008176640000);
    }

    #[test]
    fn test_factorial_overflow_returns_zero() {
        assert_eq!(factorial(21), 0);
        assert_eq!(factorial(100), 0);
    }

    #[test]
    fn test_is_prime() {
        assert!(!is_prime(0));
        assert!(!is_prime(1));
        assert!(is_prime(2));
        assert!(is_prime(3));
        assert!(!is_prime(4));
        assert!(is_prime(17));
        assert!(is_prime(97));
        assert!(!is_prime(100));
    }

    // ========== 颜色处理测试 ==========

    #[test]
    fn test_parse_hex_color_six_digit() {
        assert_eq!(parse_hex_color("#ff0000"), Ok((255, 0, 0)));
        assert_eq!(parse_hex_color("#00ff00"), Ok((0, 255, 0)));
        assert_eq!(parse_hex_color("#0000ff"), Ok((0, 0, 255)));
        assert_eq!(parse_hex_color("#ffffff"), Ok((255, 255, 255)));
        assert_eq!(parse_hex_color("#000000"), Ok((0, 0, 0)));
    }

    #[test]
    fn test_parse_hex_color_three_digit() {
        assert_eq!(parse_hex_color("#fff"), Ok((255, 255, 255)));
        assert_eq!(parse_hex_color("#000"), Ok((0, 0, 0)));
        assert_eq!(parse_hex_color("#f00"), Ok((255, 0, 0)));
    }

    #[test]
    fn test_parse_hex_color_without_hash() {
        assert_eq!(parse_hex_color("ff0000"), Ok((255, 0, 0)));
    }

    #[test]
    fn test_parse_hex_color_invalid() {
        assert!(parse_hex_color("#gggggg").is_err());
        assert!(parse_hex_color("#ff").is_err());
        assert!(parse_hex_color("#ffffff00").is_err());
    }

    #[test]
    fn test_parse_rgb_color_basic() {
        assert_eq!(parse_rgb_color("rgb(255, 0, 0)"), Ok((255, 0, 0)));
        assert_eq!(parse_rgb_color("rgb(0,255,0)"), Ok((0, 255, 0)));
        assert_eq!(parse_rgb_color("rgb(255,255,255)"), Ok((255, 255, 255)));
    }

    #[test]
    fn test_parse_rgb_color_without_wrapper() {
        assert_eq!(parse_rgb_color("255, 0, 0"), Ok((255, 0, 0)));
    }

    #[test]
    fn test_parse_rgb_color_invalid() {
        assert!(parse_rgb_color("rgb(255)").is_err());
        assert!(parse_rgb_color("rgb(256, 0, 0)").is_err());
    }

    #[test]
    fn test_parse_color_hex_format() {
        assert_eq!(parse_color("#ff0000"), Ok((255, 0, 0)));
        assert_eq!(parse_color("fff"), Ok((255, 255, 255)));
    }

    #[test]
    fn test_parse_color_rgb_format() {
        assert_eq!(parse_color("rgb(255, 0, 0)"), Ok((255, 0, 0)));
    }

    #[test]
    fn test_parse_color_invalid() {
        assert!(parse_color("invalid").is_err());
        assert!(parse_color("red").is_err());
    }

    #[test]
    fn test_lighten_color_full() {
        assert_eq!(lighten_color("#000000", 100.0), Ok("#ffffff".to_string()));
    }

    #[test]
    fn test_lighten_color_zero() {
        assert_eq!(lighten_color("#000000", 0.0), Ok("#000000".to_string()));
    }

    #[test]
    fn test_lighten_color_half() {
        assert_eq!(lighten_color("#ff0000", 50.0), Ok("#ff7f7f".to_string()));
    }

    #[test]
    fn test_lighten_color_short_hex() {
        assert_eq!(lighten_color("#000", 100.0), Ok("#ffffff".to_string()));
    }

    #[test]
    fn test_darken_color_full() {
        assert_eq!(darken_color("#ffffff", 100.0), Ok("#000000".to_string()));
    }

    #[test]
    fn test_darken_color_zero() {
        assert_eq!(darken_color("#ffffff", 0.0), Ok("#ffffff".to_string()));
    }

    #[test]
    fn test_darken_color_half() {
        assert_eq!(darken_color("#ff0000", 50.0), Ok("#7f0000".to_string()));
    }

    // ========== 星座索引测试 ==========

    #[test]
    fn test_get_zodiac_index_boundaries() {
        assert_eq!(get_zodiac_index(1, 19), 0);
        assert_eq!(get_zodiac_index(1, 20), 1);
        assert_eq!(get_zodiac_index(2, 18), 1);
        assert_eq!(get_zodiac_index(2, 19), 2);
        assert_eq!(get_zodiac_index(12, 21), 11);
        assert_eq!(get_zodiac_index(12, 22), 0);
    }

    #[test]
    fn test_get_zodiac_index_all_months() {
        assert_eq!(get_zodiac_index(3, 21), 3);
        assert_eq!(get_zodiac_index(4, 20), 4);
        assert_eq!(get_zodiac_index(5, 21), 5);
        assert_eq!(get_zodiac_index(6, 22), 6);
        assert_eq!(get_zodiac_index(7, 23), 7);
        assert_eq!(get_zodiac_index(8, 23), 8);
        assert_eq!(get_zodiac_index(9, 23), 9);
        assert_eq!(get_zodiac_index(10, 24), 10);
        assert_eq!(get_zodiac_index(11, 23), 11);
    }

    #[test]
    fn test_get_zodiac_index_invalid_month() {
        assert_eq!(get_zodiac_index(13, 1), 0);
        assert_eq!(get_zodiac_index(0, 1), 0);
    }
}
