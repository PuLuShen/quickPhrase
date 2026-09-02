//! 动态变量替换实现。
//!
//! 由原 `process_dynamic_phrase` 函数拆分而来，按职责划分为多个子函数，
//! 由 `mod.rs` 中的 `process_dynamic_phrase` 方法依次调用。
//!
//! 修复说明（问题41）：
//! - 旧实现在函数早期（datetime 段）已 replace 过 `{{iso_time}}`、`{{utc_time}}`、
//!   `{{rfc2822_time}}`、`{{http_time}}`，但末尾"编程开发变量"段又重复处理一遍，
//!   且第二次重新调用 `chrono::Utc::now()`，时间可能与开头不一致。
//! - 由于占位符在第一次 replace 后已被替换为具体值，第二次 replace 实际是空操作，
//!   但仍属冗余代码且容易误导。本次拆分将重复处理彻底删除。

use arboard::Clipboard;
use chrono::Datelike;
use md5::Md5;
use nanoid::nanoid;
use rand::Rng;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use std::collections::HashMap;
use std::env;
use sysinfo::System;
use uuid::Uuid;

use crate::output::data::*;

/// 不带参数的内置动态变量。前端读取此列表，避免维护第二份白名单。
pub const SIMPLE_VARIABLE_NAMES: &[&str] = &[
    "datetime", "date", "time", "year", "month", "day", "hour", "minute", "second",
    "weekday", "weekday_short", "clipboard", "uuid", "newline", "nl", "tab", "timestamp",
    "timestamp_ms", "week_of_year", "quarter", "is_leap_year", "days_in_month", "iso_time",
    "utc_time", "rfc2822_time", "http_time", "relative_time", "os_type", "os_version",
    "hostname", "username", "home_dir", "temp_dir", "current_dir", "cpu_count", "memory_total",
    "local_ip", "mac_address", "random_bool", "random_color", "color", "color_rgb", "color_hsl",
    "color_name", "cn_name", "cn_name_male", "cn_name_female", "cn_surname", "en_name",
    "en_first_name", "en_last_name", "phone_cn", "email", "blood_type", "zodiac",
    "chinese_zodiac",
];
use crate::output::format::*;
use crate::output::regex::*;

// ========== 时间日期变量 ==========

/// 处理时间日期相关变量（含 ISO/UTC/RFC2822/HTTP 时间，仅处理一次）
pub fn process_datetime_vars(mut result: String, now: &chrono::DateTime<chrono::Local>) -> String {
    result = result.replace("{{datetime}}", &now.format("%Y-%m-%d %H:%M:%S").to_string());
    result = result.replace("{{date}}", &now.format("%Y-%m-%d").to_string());
    result = result.replace("{{time}}", &now.format("%H:%M:%S").to_string());
    result = result.replace("{{year}}", &now.format("%Y").to_string());
    result = result.replace("{{month}}", &now.format("%m").to_string());
    result = result.replace("{{day}}", &now.format("%d").to_string());
    result = result.replace("{{hour}}", &now.format("%H").to_string());
    result = result.replace("{{minute}}", &now.format("%M").to_string());
    result = result.replace("{{second}}", &now.format("%S").to_string());

    let weekdays = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
    let weekday_short = ["一", "二", "三", "四", "五", "六", "日"];
    let weekday_num = now.weekday().num_days_from_monday() as usize;
    result = result.replace("{{weekday}}", weekdays[weekday_num]);
    result = result.replace("{{weekday_short}}", weekday_short[weekday_num]);

    // 时间戳
    result = result.replace("{{timestamp}}", &now.timestamp().to_string());
    result = result.replace("{{timestamp_ms}}", &now.timestamp_millis().to_string());
    result = result.replace("{{week_of_year}}", &now.iso_week().week().to_string());

    let quarter = (now.month() - 1) / 3 + 1;
    result = result.replace("{{quarter}}", &quarter.to_string());

    let is_leap_year = if chrono::NaiveDate::from_ymd_opt(now.year(), 2, 29).is_some() {
        "true"
    } else {
        "false"
    };
    result = result.replace("{{is_leap_year}}", is_leap_year);

    let days_in_month = if now.month() == 12 {
        31
    } else {
        chrono::NaiveDate::from_ymd_opt(now.year(), now.month() + 1, 1)
            .unwrap()
            .pred_opt()
            .unwrap()
            .day()
    };
    result = result.replace("{{days_in_month}}", &days_in_month.to_string());

    // ISO/UTC/RFC2822/HTTP 时间（仅处理一次，避免问题41的重复处理）
    result = result.replace("{{iso_time}}", &now.to_rfc3339());
    result = result.replace("{{utc_time}}", &chrono::Utc::now().to_rfc3339());
    result = result.replace("{{rfc2822_time}}", &now.to_rfc2822());
    result = result.replace(
        "{{http_time}}",
        &now.format("%a, %d %b %Y %H:%M:%S GMT").to_string(),
    );

    let relative_time = format_relative_time(*now);
    result = result.replace("{{relative_time}}", &relative_time);

    // 自定义日期格式
    result = DATE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let format = &caps[1];
            now.format(format).to_string()
        })
        .to_string();

    result
}

/// 处理日期时间增强变量（带参数：日期加减/差/格式化/周末判断/倒计时/时长）
pub fn process_date_advanced_vars(mut result: String) -> String {
    result = DATE_ADD_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let date_str = &caps[1];
            let days_str = &caps[2];
            match parse_date_and_add(date_str, days_str, true) {
                Ok(date) => date,
                Err(e) => format!("[错误: {}]", e),
            }
        })
        .to_string();

    result = DATE_SUB_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let date_str = &caps[1];
            let days_str = &caps[2];
            match parse_date_and_add(date_str, days_str, false) {
                Ok(date) => date,
                Err(e) => format!("[错误: {}]", e),
            }
        })
        .to_string();

    result = DATE_DIFF_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let date1_str = &caps[1];
            let date2_str = &caps[2];
            match calculate_date_diff(date1_str, date2_str) {
                Ok(days) => days.to_string(),
                Err(e) => format!("[错误: {}]", e),
            }
        })
        .to_string();

    result = DATE_FORMAT_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let date_str = &caps[1];
            let format_str = &caps[2];
            match format_date(date_str, format_str) {
                Ok(formatted) => formatted,
                Err(e) => format!("[错误: {}]", e),
            }
        })
        .to_string();

    result = DATE_IS_WEEKEND_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let date_str = &caps[1];
            match is_weekend(date_str) {
                Ok(is_weekend) => is_weekend.to_string(),
                Err(e) => format!("[错误: {}]", e),
            }
        })
        .to_string();

    result = DATE_COUNTDOWN_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let target_date_str = &caps[1];
            match calculate_countdown(target_date_str) {
                Ok(countdown) => countdown,
                Err(e) => format!("[错误: {}]", e),
            }
        })
        .to_string();

    result = DURATION_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let seconds_str = &caps[1];
            match format_duration(seconds_str) {
                Ok(duration) => duration,
                Err(e) => format!("[错误: {}]", e),
            }
        })
        .to_string();

    result
}

// ========== 系统信息变量 ==========

/// 处理系统信息相关变量
pub fn process_system_vars(mut result: String) -> String {
    #[cfg(target_os = "windows")]
    let os_type = "Windows";
    #[cfg(target_os = "macos")]
    let os_type = "macOS";
    #[cfg(target_os = "linux")]
    let os_type = "Linux";
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    let os_type = "Unknown";
    result = result.replace("{{os_type}}", os_type);

    let os_version = System::os_version().unwrap_or_else(|| "Unknown".to_string());
    result = result.replace("{{os_version}}", &os_version);

    let hostname = hostname::get()
        .map(|h| h.to_string_lossy().to_string())
        .unwrap_or_else(|_| "Unknown".to_string());
    result = result.replace("{{hostname}}", &hostname);

    let username = whoami::username();
    result = result.replace("{{username}}", &username);

    let home_dir = dirs::home_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "Unknown".to_string());
    result = result.replace("{{home_dir}}", &home_dir);

    let temp_dir = std::env::temp_dir().to_string_lossy().to_string();
    result = result.replace("{{temp_dir}}", &temp_dir);

    let current_dir = std::env::current_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "Unknown".to_string());
    result = result.replace("{{current_dir}}", &current_dir);

    let cpu_count = num_cpus::get().to_string();
    result = result.replace("{{cpu_count}}", &cpu_count);

    result = result.replace("{{memory_total}}", &format!("{:.2}", *MEMORY_TOTAL_GB));

    // 网络信息
    let local_ip = local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "Unknown".to_string());
    result = result.replace("{{local_ip}}", &local_ip);

    let mac_address = get_mac_address().unwrap_or_else(|| "Unknown".to_string());
    result = result.replace("{{mac_address}}", &mac_address);

    result
}

// ========== 输入/环境变量 ==========

/// 处理输入与环境变量
pub fn process_input_env_vars(mut result: String) -> String {
    result = result.replace("{{newline}}", "\n");
    result = result.replace("{{nl}}", "\n");
    result = result.replace("{{tab}}", "\t");

    if let Ok(mut clipboard) = Clipboard::new() {
        if let Ok(clipboard_content) = clipboard.get_text() {
            result = result.replace("{{clipboard}}", &clipboard_content);
        }
    }

    result = result.replace("{{uuid}}", &Uuid::new_v4().to_string());

    result = ENV_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let var_name = &caps[1];
            if ALLOWED_ENV_VARS.contains(&var_name) {
                env::var(var_name).unwrap_or_default()
            } else {
                log::warn!(
                    "尝试访问未授权的环境变量: name_length={}",
                    var_name.chars().count()
                );
                format!("[未授权: {}]", var_name)
            }
        })
        .to_string();

    result
}

// ========== 随机生成变量 ==========

/// 处理随机生成相关变量
pub fn process_random_vars(mut result: String) -> String {
    result = RANDOM_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let mut min: i64 = caps[1].parse().unwrap_or(0);
            let mut max: i64 = caps[2].parse().unwrap_or(100);
            if min > max {
                std::mem::swap(&mut min, &mut max);
            }
            let mut rng = rand::thread_rng();
            rng.gen_range(min..=max).to_string()
        })
        .to_string();

    result = RANDOM_STR_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let len: usize = caps[1].parse().unwrap_or(8);
            let chars: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
                .chars()
                .collect();
            let mut rng = rand::thread_rng();
            (0..len)
                .map(|_| chars[rng.gen_range(0..chars.len())])
                .collect::<String>()
        })
        .to_string();

    result = RANDOM_HEX_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let len: usize = caps[1].parse().unwrap_or(8);
            let chars: Vec<char> = "0123456789abcdef".chars().collect();
            let mut rng = rand::thread_rng();
            (0..len)
                .map(|_| chars[rng.gen_range(0..chars.len())])
                .collect::<String>()
        })
        .to_string();

    result = RANDOM_INT_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let mut min: i64 = caps[1].parse().unwrap_or(0);
            let mut max: i64 = caps[2].parse().unwrap_or(100);
            if min > max {
                std::mem::swap(&mut min, &mut max);
            }
            let mut rng = rand::thread_rng();
            rng.gen_range(min..=max).to_string()
        })
        .to_string();

    result = RANDOM_FLOAT_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let mut min: f64 = caps[1].parse().unwrap_or(0.0);
            let mut max: f64 = caps[2].parse().unwrap_or(1.0);
            if min > max {
                std::mem::swap(&mut min, &mut max);
            }
            let precision: usize = caps
                .get(3)
                .and_then(|m| m.as_str().parse().ok())
                .unwrap_or(2);
            let mut rng = rand::thread_rng();
            let value = rng.gen_range(min..=max);
            format!("{:.1$}", value, precision)
        })
        .to_string();

    if RANDOM_BOOL_RE.is_match(&result) {
        let mut rng = rand::thread_rng();
        let bool_val = rng.gen_bool(0.5).to_string();
        result = RANDOM_BOOL_RE
            .replace_all(&result, bool_val.as_str())
            .to_string();
    }

    if RANDOM_COLOR_RE.is_match(&result) {
        let mut rng = rand::thread_rng();
        let color_val = format!(
            "#{:02x}{:02x}{:02x}",
            rng.gen_range(0..=255),
            rng.gen_range(0..=255),
            rng.gen_range(0..=255)
        );
        result = RANDOM_COLOR_RE
            .replace_all(&result, color_val.as_str())
            .to_string();
    }

    // {{color}} - 随机颜色（同 random_color）
    if result.contains("{{color}}") {
        let mut rng = rand::thread_rng();
        let color_val = format!(
            "#{:02x}{:02x}{:02x}",
            rng.gen_range(0..=255),
            rng.gen_range(0..=255),
            rng.gen_range(0..=255)
        );
        result = result.replace("{{color}}", &color_val);
    }

    result
}

// ========== 颜色相关变量 ==========

/// 处理颜色相关变量（RGB/HSL/名称/转换/调色板/变亮变暗）
pub fn process_color_vars(mut result: String) -> String {
    if COLOR_RGB_RE.is_match(&result) {
        let mut rng = rand::thread_rng();
        let r = rng.gen_range(0..=255);
        let g = rng.gen_range(0..=255);
        let b = rng.gen_range(0..=255);
        let color_val = format!("rgb({}, {}, {})", r, g, b);
        result = COLOR_RGB_RE
            .replace_all(&result, color_val.as_str())
            .to_string();
    }

    if COLOR_HSL_RE.is_match(&result) {
        let mut rng = rand::thread_rng();
        let h = rng.gen_range(0..360);
        let s = rng.gen_range(50..=100);
        let l = rng.gen_range(50..=80);
        let color_val = format!("hsl({}, {}%, {}%)", h, s, l);
        result = COLOR_HSL_RE
            .replace_all(&result, color_val.as_str())
            .to_string();
    }

    if COLOR_NAME_RE.is_match(&result) {
        let mut rng = rand::thread_rng();
        let color_name = COLOR_NAMES[rng.gen_range(0..COLOR_NAMES.len())];
        result = COLOR_NAME_RE.replace_all(&result, color_name).to_string();
    }

    result = HEX_TO_RGB_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let hex = caps[1].trim().trim_start_matches('#');
            if hex.len() == 6 {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    u8::from_str_radix(&hex[0..2], 16),
                    u8::from_str_radix(&hex[2..4], 16),
                    u8::from_str_radix(&hex[4..6], 16),
                ) {
                    return format!("rgb({}, {}, {})", r, g, b);
                }
            }
            format!("[错误: 无效的十六进制颜色: {}]", &caps[1])
        })
        .to_string();

    result = RGB_TO_HEX_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let r: u8 = caps[1].parse().unwrap_or(0);
            let g: u8 = caps[2].parse().unwrap_or(0);
            let b: u8 = caps[3].parse().unwrap_or(0);
            format!("#{:02x}{:02x}{:02x}", r, g, b)
        })
        .to_string();

    result = COLOR_PALETTE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let count: usize = caps[1].parse().unwrap_or(5).clamp(1, 20);
            let mut rng = rand::thread_rng();
            let colors: Vec<String> = (0..count)
                .map(|_| {
                    format!(
                        "#{:02x}{:02x}{:02x}",
                        rng.gen_range(0..=255),
                        rng.gen_range(0..=255),
                        rng.gen_range(0..=255)
                    )
                })
                .collect();
            colors.join(", ")
        })
        .to_string();

    result = COLOR_LIGHTEN_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let color = caps[1].trim();
            let ratio: f64 = caps[2]
                .parse::<f64>()
                .unwrap_or(20.0)
                .clamp(0.0, 100.0);
            match lighten_color(color, ratio) {
                Ok(lightened) => lightened,
                Err(e) => format!("[错误: {}]", e),
            }
        })
        .to_string();

    result = COLOR_DARKEN_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let color = caps[1].trim();
            let ratio: f64 = caps[2]
                .parse::<f64>()
                .unwrap_or(20.0)
                .clamp(0.0, 100.0);
            match darken_color(color, ratio) {
                Ok(darkened) => darkened,
                Err(e) => format!("[错误: {}]", e),
            }
        })
        .to_string();

    result
}

// ========== 杂项变量（lorem/counter/select/if/repeat） ==========

/// 处理 Lorem 文本、计数器、选择、条件、重复变量
pub fn process_misc_vars(
    mut result: String,
    counters: &mut HashMap<String, i64>,
) -> String {
    result = LOREM_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let word_count: usize = caps[1].parse().unwrap_or(10).min(10000);
            let lorem_words = vec![
                "lorem",
                "ipsum",
                "dolor",
                "sit",
                "amet",
                "consectetur",
                "adipiscing",
                "elit",
                "sed",
                "do",
                "eiusmod",
                "tempor",
                "incididunt",
                "ut",
                "labore",
                "et",
                "dolore",
                "magna",
                "aliqua",
            ];
            let mut rng = rand::thread_rng();
            (0..word_count)
                .map(|_| lorem_words[rng.gen_range(0..lorem_words.len())])
                .collect::<Vec<_>>()
                .join(" ")
        })
        .to_string();

    result = COUNTER_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let name = caps[1].to_string();
            let start: i64 = caps
                .get(2)
                .and_then(|m| m.as_str().parse().ok())
                .unwrap_or(0);
            let step: i64 = caps
                .get(3)
                .and_then(|m| m.as_str().parse().ok())
                .unwrap_or(1);

            let counter = counters.entry(name).or_insert(start);
            let current = *counter;
            *counter += step;
            current.to_string()
        })
        .to_string();

    result = SELECT_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let options: Vec<&str> = caps[1].split('|').collect();
            if options.is_empty() {
                return String::new();
            }
            let mut rng = rand::thread_rng();
            let index = rng.gen_range(0..options.len());
            options[index].to_string()
        })
        .to_string();

    result = IF_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let condition = &caps[1];
            let true_value = &caps[2];
            let false_value = &caps[3];
            if !condition.trim().is_empty() {
                true_value.to_string()
            } else {
                false_value.to_string()
            }
        })
        .to_string();

    result = REPEAT_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let count: usize = caps[1].parse().unwrap_or(1).min(10000);
            let content = &caps[2];
            content.repeat(count)
        })
        .to_string();

    result
}

// ========== 数学计算变量 ==========

/// 处理数学表达式与单/双/多参数运算
pub fn process_math_vars(mut result: String) -> String {
    result = CALC_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let expr = &caps[1];
            evaluate_math_expression(expr)
        })
        .to_string();

    result = MATH_1OP_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let op: &str = &caps[1];
            let raw: &str = &caps[2];
            match op {
                "sqrt" => {
                    let value: f64 = raw.parse().unwrap_or(0.0);
                    format_number(value.sqrt())
                }
                "abs" => {
                    let value: f64 = raw.parse().unwrap_or(0.0);
                    format_number(value.abs())
                }
                "round" => {
                    let value: f64 = raw.parse().unwrap_or(0.0);
                    format_number(value.round())
                }
                "floor" => {
                    let value: f64 = raw.parse().unwrap_or(0.0);
                    format_number(value.floor())
                }
                "ceil" => {
                    let value: f64 = raw.parse().unwrap_or(0.0);
                    format_number(value.ceil())
                }
                "factorial" => {
                    let n: u64 = raw.parse().unwrap_or(0);
                    factorial(n).to_string()
                }
                "is_prime" => {
                    let n: u64 = raw.parse().unwrap_or(0);
                    is_prime(n).to_string()
                }
                "is_even" => {
                    let n: i64 = raw.parse().unwrap_or(0);
                    (n % 2 == 0).to_string()
                }
                "is_odd" => {
                    let n: i64 = raw.parse().unwrap_or(0);
                    (n % 2 != 0).to_string()
                }
                "ln" => {
                    let value: f64 = raw.parse().unwrap_or(0.0);
                    if value <= 0.0 {
                        "[错误: 自然对数的参数必须大于零]".to_string()
                    } else {
                        format_number(value.ln())
                    }
                }
                "exp" => {
                    let value: f64 = raw.parse().unwrap_or(0.0);
                    format_number(value.exp())
                }
                "sin" => {
                    let value: f64 = raw.parse().unwrap_or(0.0);
                    format_number(value.sin())
                }
                "cos" => {
                    let value: f64 = raw.parse().unwrap_or(0.0);
                    format_number(value.cos())
                }
                "tan" => {
                    let value: f64 = raw.parse().unwrap_or(0.0);
                    format_number(value.tan())
                }
                _ => raw.to_string(),
            }
        })
        .to_string();

    result = MATH_2OP_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let op: &str = &caps[1];
            let a_raw: &str = &caps[2];
            let b_raw: &str = &caps[3];
            match op {
                "add" => {
                    let a: f64 = a_raw.parse().unwrap_or(0.0);
                    let b: f64 = b_raw.parse().unwrap_or(0.0);
                    format_number(a + b)
                }
                "sub" => {
                    let a: f64 = a_raw.parse().unwrap_or(0.0);
                    let b: f64 = b_raw.parse().unwrap_or(0.0);
                    format_number(a - b)
                }
                "mul" => {
                    let a: f64 = a_raw.parse().unwrap_or(0.0);
                    let b: f64 = b_raw.parse().unwrap_or(0.0);
                    format_number(a * b)
                }
                "div" => {
                    let a: f64 = a_raw.parse().unwrap_or(0.0);
                    let b: f64 = b_raw.parse().unwrap_or(0.0);
                    if b == 0.0 {
                        "[错误: 除数不能为零]".to_string()
                    } else {
                        format_number(a / b)
                    }
                }
                "mod" => {
                    let a: f64 = a_raw.parse().unwrap_or(0.0);
                    let b: f64 = b_raw.parse().unwrap_or(0.0);
                    if b == 0.0 {
                        "[错误: 取模的除数不能为零]".to_string()
                    } else {
                        format_number(a % b)
                    }
                }
                "pow" => {
                    let base: f64 = a_raw.parse().unwrap_or(0.0);
                    let exp: f64 = b_raw.parse().unwrap_or(0.0);
                    format_number(base.powf(exp))
                }
                "min" => {
                    let a: f64 = a_raw.parse().unwrap_or(0.0);
                    let b: f64 = b_raw.parse().unwrap_or(0.0);
                    format_number(a.min(b))
                }
                "max" => {
                    let a: f64 = a_raw.parse().unwrap_or(0.0);
                    let b: f64 = b_raw.parse().unwrap_or(0.0);
                    format_number(a.max(b))
                }
                "gcd" => {
                    let a: i64 = a_raw.parse().unwrap_or(0);
                    let b: i64 = b_raw.parse().unwrap_or(0);
                    gcd(a.abs(), b.abs()).to_string()
                }
                "lcm" => {
                    let a: i64 = a_raw.parse().unwrap_or(0);
                    let b: i64 = b_raw.parse().unwrap_or(0);
                    lcm(a.abs(), b.abs()).to_string()
                }
                "percent" => {
                    let part: f64 = a_raw.parse().unwrap_or(0.0);
                    let total: f64 = b_raw.parse().unwrap_or(0.0);
                    if total == 0.0 {
                        "[错误: 总数不能为零]".to_string()
                    } else {
                        format!("{:.2}%", (part / total) * 100.0)
                    }
                }
                "log" => {
                    let num: f64 = a_raw.parse().unwrap_or(0.0);
                    let base: f64 = b_raw.parse().unwrap_or(0.0);
                    if num <= 0.0 {
                        "[错误: 对数的真数必须大于零]".to_string()
                    } else if base <= 0.0 || base == 1.0 {
                        "[错误: 对数的底数必须大于零且不等于1]".to_string()
                    } else {
                        format_number(num.log(base))
                    }
                }
                _ => format!(
                    "{{{{{op}:{a_raw}:{b_raw}}}}}",
                    op = op,
                    a_raw = a_raw,
                    b_raw = b_raw
                ),
            }
        })
        .to_string();

    result = SUM_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let params = &caps[1];
            let numbers: Vec<f64> = params
                .split(':')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            format_number(numbers.iter().sum())
        })
        .to_string();

    result = AVG_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let params = &caps[1];
            let numbers: Vec<f64> = params
                .split(':')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            if numbers.is_empty() {
                "[错误: 没有有效的数字]".to_string()
            } else {
                format_number(numbers.iter().sum::<f64>() / numbers.len() as f64)
            }
        })
        .to_string();

    result
}

// ========== 编码转换变量 ==========

/// 处理 Base64/URL/HTML/Unicode/Hex/字符编码 转换
pub fn process_encoding_vars(mut result: String) -> String {
    result = BASE64_ENCODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            use base64::Engine;
            base64::engine::general_purpose::STANDARD.encode(text.as_bytes())
        })
        .to_string();

    result = BASE64_DECODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            use base64::Engine;
            match base64::engine::general_purpose::STANDARD.decode(text.as_bytes()) {
                Ok(bytes) => String::from_utf8_lossy(&bytes).to_string(),
                Err(_) => format!("[Base64解码错误: {}]", text),
            }
        })
        .to_string();

    result = URL_ENCODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            urlencoding::encode(text).to_string()
        })
        .to_string();

    result = URL_DECODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            match urlencoding::decode(text) {
                Ok(decoded) => decoded.to_string(),
                Err(_) => format!("[URL解码错误: {}]", text),
            }
        })
        .to_string();

    result = HTML_ENCODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            html_escape::encode_text(text).to_string()
        })
        .to_string();

    result = HTML_DECODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            html_escape::decode_html_entities(text).to_string()
        })
        .to_string();

    result = UNICODE_ENCODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            text.chars()
                .map(|c| format!("\\u{:04x}", c as u32))
                .collect::<String>()
        })
        .to_string();

    result = UNICODE_DECODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let mut result = String::new();
            let mut chars = text.chars().peekable();
            while let Some(c) = chars.next() {
                if c == '\\' && chars.peek() == Some(&'u') {
                    chars.next();
                    let hex: String = chars.by_ref().take(4).collect();
                    if let Ok(code) = u32::from_str_radix(&hex, 16) {
                        if let Some(ch) = char::from_u32(code) {
                            result.push(ch);
                        } else {
                            result.push_str(&format!("\\u{}", hex));
                        }
                    } else {
                        result.push_str(&format!("\\u{}", hex));
                    }
                } else {
                    result.push(c);
                }
            }
            result
        })
        .to_string();

    result = HEX_ENCODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            text.as_bytes()
                .iter()
                .map(|b| format!("{:02x}", b))
                .collect::<String>()
        })
        .to_string();

    result = HEX_DECODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let hex_str: String = text.chars().filter(|c| c.is_ascii_hexdigit()).collect();

            if hex_str.len() % 2 != 0 {
                return "[十六进制解码错误: 长度必须为偶数]".to_string();
            }

            (0..hex_str.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex_str[i..i + 2], 16))
                .collect::<Result<Vec<_>, _>>()
                .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
                .unwrap_or_else(|_| format!("[十六进制解码错误: {}]", text))
        })
        .to_string();

    result = CHAR_CODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            if let Some(first_char) = text.chars().next() {
                (first_char as u32).to_string()
            } else {
                "[错误: 空字符]".to_string()
            }
        })
        .to_string();

    result = CHAR_FROM_CODE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let code_str = &caps[1];
            match code_str.parse::<u32>() {
                Ok(code) => match char::from_u32(code) {
                    Some(ch) => ch.to_string(),
                    None => format!("[错误: 无效的Unicode码: {}]", code),
                },
                Err(_) => format!("[错误: 无效的数字: {}]", code_str),
            }
        })
        .to_string();

    result
}

// ========== 编程开发变量 ==========

/// 处理哈希、NanoID、JSON 格式化、数字格式化等编程开发变量
pub fn process_program_vars(mut result: String) -> String {
    result = MD5_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let mut hasher = Md5::new();
            hasher.update(text.as_bytes());
            format!("{:x}", hasher.finalize())
        })
        .to_string();

    result = SHA1_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let mut hasher = Sha1::new();
            hasher.update(text.as_bytes());
            format!("{:x}", hasher.finalize())
        })
        .to_string();

    result = SHA256_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let mut hasher = Sha256::new();
            hasher.update(text.as_bytes());
            format!("{:x}", hasher.finalize())
        })
        .to_string();

    result = SHA512_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let mut hasher = Sha512::new();
            hasher.update(text.as_bytes());
            format!("{:x}", hasher.finalize())
        })
        .to_string();

    result = NANOID_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let len: usize = caps[1].parse().unwrap_or(21);
            nanoid!(len)
        })
        .to_string();

    result = JSON_PRETTY_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            match serde_json::from_str::<serde_json::Value>(text) {
                Ok(json) => serde_json::to_string_pretty(&json).unwrap_or_else(|_| text.to_string()),
                Err(_) => "[JSON解析错误]".to_string(),
            }
        })
        .to_string();

    result = JSON_MINIFY_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            match serde_json::from_str::<serde_json::Value>(text) {
                Ok(json) => serde_json::to_string(&json).unwrap_or_else(|_| text.to_string()),
                Err(_) => "[JSON解析错误]".to_string(),
            }
        })
        .to_string();

    result = FORMAT_NUMBER_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let num_str = &caps[1];
            let format = &caps[2];
            match num_str.parse::<f64>() {
                Ok(num) => format_number_with_format(num, format),
                Err(_) => format!("[无效数字: {}]", num_str),
            }
        })
        .to_string();

    result = FORMAT_CURRENCY_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let num_str = &caps[1];
            let currency = &caps[2];
            match num_str.parse::<f64>() {
                Ok(num) => format_currency(num, currency),
                Err(_) => format!("[无效数字: {}]", num_str),
            }
        })
        .to_string();

    result = FORMAT_PERCENT_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let num_str = &caps[1];
            let decimals: usize = caps[2].parse().unwrap_or(2);
            match num_str.parse::<f64>() {
                Ok(num) => format!("{:.*}%", decimals, num * 100.0),
                Err(_) => format!("[无效数字: {}]", num_str),
            }
        })
        .to_string();

    result = FORMAT_FILESIZE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let bytes_str = &caps[1];
            match bytes_str.parse::<u64>() {
                Ok(bytes) => format_filesize(bytes),
                Err(_) => format!("[无效字节数: {}]", bytes_str),
            }
        })
        .to_string();

    result = FORMAT_DURATION_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let seconds_str = &caps[1];
            match format_duration(seconds_str) {
                Ok(formatted) => formatted,
                Err(_) => format!("[无效秒数: {}]", seconds_str),
            }
        })
        .to_string();

    result
}

// ========== 人物信息变量 ==========

/// 处理人物信息相关变量（姓名/邮箱/手机号/血型/星座/生肖/年龄/密码/地址等）
pub fn process_person_vars(mut result: String, now: &chrono::DateTime<chrono::Local>) -> String {
    let mut rng = rand::thread_rng();

    if result.contains("{{cn_name}}") {
        let surname = CN_SURNAMES[rng.gen_range(0..CN_SURNAMES.len())];
        let all_names: Vec<&&str> = CN_MALE_NAMES.iter().chain(CN_FEMALE_NAMES.iter()).collect();
        let name = all_names[rng.gen_range(0..all_names.len())];
        result = result.replace("{{cn_name}}", &format!("{}{}", surname, name));
    }

    if result.contains("{{cn_name_male}}") {
        let surname = CN_SURNAMES[rng.gen_range(0..CN_SURNAMES.len())];
        let name = CN_MALE_NAMES[rng.gen_range(0..CN_MALE_NAMES.len())];
        result = result.replace("{{cn_name_male}}", &format!("{}{}", surname, name));
    }

    if result.contains("{{cn_name_female}}") {
        let surname = CN_SURNAMES[rng.gen_range(0..CN_SURNAMES.len())];
        let name = CN_FEMALE_NAMES[rng.gen_range(0..CN_FEMALE_NAMES.len())];
        result = result.replace("{{cn_name_female}}", &format!("{}{}", surname, name));
    }

    if result.contains("{{cn_surname}}") {
        let surname = CN_SURNAMES[rng.gen_range(0..CN_SURNAMES.len())];
        result = result.replace("{{cn_surname}}", surname);
    }

    if result.contains("{{en_name}}") {
        let all_first_names: Vec<&&str> = EN_MALE_FIRST_NAMES
            .iter()
            .chain(EN_FEMALE_FIRST_NAMES.iter())
            .collect();
        let first_name = all_first_names[rng.gen_range(0..all_first_names.len())];
        let last_name = EN_LAST_NAMES[rng.gen_range(0..EN_LAST_NAMES.len())];
        result = result.replace("{{en_name}}", &format!("{} {}", first_name, last_name));
    }

    if result.contains("{{en_first_name}}") {
        let all_first_names: Vec<&&str> = EN_MALE_FIRST_NAMES
            .iter()
            .chain(EN_FEMALE_FIRST_NAMES.iter())
            .collect();
        let first_name = all_first_names[rng.gen_range(0..all_first_names.len())];
        result = result.replace("{{en_first_name}}", first_name);
    }

    if result.contains("{{en_last_name}}") {
        let last_name = EN_LAST_NAMES[rng.gen_range(0..EN_LAST_NAMES.len())];
        result = result.replace("{{en_last_name}}", last_name);
    }

    if result.contains("{{phone_cn}}") {
        let prefixes = [
            "130", "131", "132", "133", "134", "135", "136", "137", "138", "139", "150", "151",
            "152", "153", "155", "156", "157", "158", "159", "170", "171", "172", "173", "175",
            "176", "177", "178", "180", "181", "182", "183", "184", "185", "186", "187", "188",
            "189",
        ];
        let prefix = prefixes[rng.gen_range(0..prefixes.len())];
        let suffix: String = (0..8)
            .map(|_| rng.gen_range(0..10).to_string())
            .collect();
        result = result.replace("{{phone_cn}}", &format!("{}{}", prefix, suffix));
    }

    if result.contains("{{email}}") {
        let username: String = (0..8)
            .map(|_| {
                let chars = "abcdefghijklmnopqrstuvwxyz0123456789";
                chars.chars().nth(rng.gen_range(0..chars.len())).unwrap()
            })
            .collect();
        let domain = EMAIL_DOMAINS[rng.gen_range(0..EMAIL_DOMAINS.len())];
        result = result.replace("{{email}}", &format!("{}@{}", username, domain));
    }

    if result.contains("{{blood_type}}") {
        let blood_type = BLOOD_TYPES[rng.gen_range(0..BLOOD_TYPES.len())];
        result = result.replace("{{blood_type}}", blood_type);
    }

    if result.contains("{{zodiac}}") {
        let month = now.month() as usize;
        let day = now.day() as usize;
        let zodiac_index = get_zodiac_index(month, day);
        result = result.replace("{{zodiac}}", ZODIAC_SIGNS[zodiac_index]);
    }

    if result.contains("{{chinese_zodiac}}") {
        let year = now.year();
        let mut zodiac_index = (year - 4) % 12;
        if zodiac_index < 0 {
            zodiac_index += 12;
        }
        let index = zodiac_index as usize;
        result = result.replace("{{chinese_zodiac}}", CHINESE_ZODIAC[index]);
    }

    result = AGE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let mut min: u32 = caps[1].parse().unwrap_or(18);
            let mut max: u32 = caps[2].parse().unwrap_or(60);
            if min > max {
                std::mem::swap(&mut min, &mut max);
            }
            let mut rng = rand::thread_rng();
            rng.gen_range(min..=max).to_string()
        })
        .to_string();

    result = PASSWORD_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let len: usize = caps[1].parse().unwrap_or(12).clamp(4, 64);
            let chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*";
            let mut rng = rand::thread_rng();
            (0..len)
                .map(|_| chars.chars().nth(rng.gen_range(0..chars.len())).unwrap())
                .collect::<String>()
        })
        .to_string();

    result = PROVINCE_CN_RE
        .replace_all(&result, |_caps: &regex::Captures| {
            let mut rng = rand::thread_rng();
            CN_PROVINCES[rng.gen_range(0..CN_PROVINCES.len())].to_string()
        })
        .to_string();

    result = CITY_CN_RE
        .replace_all(&result, |_caps: &regex::Captures| {
            let mut rng = rand::thread_rng();
            CN_CITIES[rng.gen_range(0..CN_CITIES.len())].to_string()
        })
        .to_string();

    result = ADDRESS_CN_RE
        .replace_all(&result, |_caps: &regex::Captures| {
            let mut rng = rand::thread_rng();
            let province = CN_PROVINCES[rng.gen_range(0..CN_PROVINCES.len())];
            let city = CN_CITIES[rng.gen_range(0..CN_CITIES.len())];
            let district = CN_DISTRICTS[rng.gen_range(0..CN_DISTRICTS.len())];
            let street = CN_STREETS[rng.gen_range(0..CN_STREETS.len())];
            let community = CN_COMMUNITIES[rng.gen_range(0..CN_COMMUNITIES.len())];
            let building = rng.gen_range(1..=30);
            let unit = rng.gen_range(1..=6);
            let room = rng.gen_range(101..=2505);
            format!(
                "{}{}{}{}{}{}栋{}单元{}",
                province, city, district, street, community, building, unit, room
            )
        })
        .to_string();

    result
}

// ========== 文本处理变量 ==========

/// 处理文本处理相关变量（大小写/反转/截取/填充/命名转换等）
pub fn process_text_vars(mut result: String) -> String {
    result = UPPER_RE
        .replace_all(&result, |caps: &regex::Captures| caps[1].to_uppercase())
        .to_string();

    result = LOWER_RE
        .replace_all(&result, |caps: &regex::Captures| caps[1].to_lowercase())
        .to_string();

    result = CAPITALIZE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let mut chars: Vec<char> = text.chars().collect();
            if let Some(first) = chars.first_mut() {
                *first = first.to_uppercase().next().unwrap_or(*first);
            }
            chars.into_iter().collect::<String>()
        })
        .to_string();

    result = TITLE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1]
                .split_whitespace()
                .map(|word| {
                    let mut chars: Vec<char> = word.chars().collect();
                    if let Some(first) = chars.first_mut() {
                        *first = first.to_uppercase().next().unwrap_or(*first);
                    }
                    chars.into_iter().collect::<String>()
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .to_string();

    result = REVERSE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1].chars().rev().collect::<String>()
        })
        .to_string();

    result = TRIM_RE
        .replace_all(&result, |caps: &regex::Captures| caps[1].trim().to_string())
        .to_string();

    result = STRIP_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1].chars().filter(|c| !c.is_whitespace()).collect::<String>()
        })
        .to_string();

    result = LENGTH_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1].chars().count().to_string()
        })
        .to_string();

    result = WORD_COUNT_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1].split_whitespace().count().to_string()
        })
        .to_string();

    result = CHAR_COUNT_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1].chars().filter(|c| !c.is_whitespace()).count().to_string()
        })
        .to_string();

    result = SUBSTRING_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let start: usize = caps[2].parse().unwrap_or(0);
            let length: usize = caps[3].parse().unwrap_or(text.len());
            let chars: Vec<char> = text.chars().collect();
            let end = (start + length).min(chars.len());
            if start >= chars.len() {
                String::new()
            } else {
                chars[start..end].iter().collect()
            }
        })
        .to_string();

    result = REPLACE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let old = &caps[2];
            let new = &caps[3];
            text.replace(old, new)
        })
        .to_string();

    result = PAD_LEFT_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let target_len: usize = caps[2].parse().unwrap_or(0);
            let pad_char = caps[3].chars().next().unwrap_or(' ');
            let current_len = text.chars().count();
            if current_len >= target_len {
                text.to_string()
            } else {
                let padding = pad_char.to_string().repeat(target_len - current_len);
                format!("{}{}", padding, text)
            }
        })
        .to_string();

    result = PAD_RIGHT_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let target_len: usize = caps[2].parse().unwrap_or(0);
            let pad_char = caps[3].chars().next().unwrap_or(' ');
            let current_len = text.chars().count();
            if current_len >= target_len {
                text.to_string()
            } else {
                let padding = pad_char.to_string().repeat(target_len - current_len);
                format!("{}{}", text, padding)
            }
        })
        .to_string();

    result = TRUNCATE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let text = &caps[1];
            let max_len: usize = caps[2].parse().unwrap_or(text.len());
            let suffix = &caps[3];
            let chars: Vec<char> = text.chars().collect();
            if chars.len() <= max_len {
                text.to_string()
            } else {
                let truncated: String = chars[..max_len].iter().collect();
                format!("{}{}", truncated, suffix)
            }
        })
        .to_string();

    result = INITIALS_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1]
                .split_whitespace()
                .filter_map(|word| word.chars().next())
                .map(|c| c.to_uppercase().next().unwrap_or(c))
                .collect::<String>()
        })
        .to_string();

    result = SLUG_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1]
                .to_lowercase()
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() {
                        c
                    } else if c.is_whitespace() {
                        '-'
                    } else {
                        c
                    }
                })
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect::<String>()
                .split('-')
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("-")
        })
        .to_string();

    result = CAMEL_CASE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            let words: Vec<&str> = caps[1]
                .split(|c: char| c.is_whitespace() || c == '_' || c == '-')
                .filter(|s| !s.is_empty())
                .collect();
            if words.is_empty() {
                return String::new();
            }
            let mut result = String::new();
            for (i, word) in words.iter().enumerate() {
                let mut chars: Vec<char> = word.chars().collect();
                if i == 0 {
                    for c in chars.iter_mut() {
                        *c = c.to_lowercase().next().unwrap_or(*c);
                    }
                } else {
                    if let Some(first) = chars.first_mut() {
                        *first = first.to_uppercase().next().unwrap_or(*first);
                    }
                    for c in chars.iter_mut().skip(1) {
                        *c = c.to_lowercase().next().unwrap_or(*c);
                    }
                }
                result.extend(chars);
            }
            result
        })
        .to_string();

    result = SNAKE_CASE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1]
                .split(|c: char| c.is_whitespace() || c == '-' || c == '_')
                .filter(|s| !s.is_empty())
                .map(|s| s.to_lowercase())
                .collect::<Vec<_>>()
                .join("_")
        })
        .to_string();

    result = KEBAB_CASE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1]
                .split(|c: char| c.is_whitespace() || c == '-' || c == '_')
                .filter(|s| !s.is_empty())
                .map(|s| s.to_lowercase())
                .collect::<Vec<_>>()
                .join("-")
        })
        .to_string();

    result = PASCAL_CASE_RE
        .replace_all(&result, |caps: &regex::Captures| {
            caps[1]
                .split(|c: char| c.is_whitespace() || c == '_' || c == '-')
                .filter(|s| !s.is_empty())
                .map(|word| {
                    let mut chars: Vec<char> = word.chars().collect();
                    if let Some(first) = chars.first_mut() {
                        *first = first.to_uppercase().next().unwrap_or(*first);
                    }
                    for c in chars.iter_mut().skip(1) {
                        *c = c.to_lowercase().next().unwrap_or(*c);
                    }
                    chars.into_iter().collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("")
        })
        .to_string();

    result = ESCAPE_HTML_RE
        .replace_all(&result, |caps: &regex::Captures| {
            html_escape::encode_text(&caps[1]).to_string()
        })
        .to_string();

    result = UNESCAPE_HTML_RE
        .replace_all(&result, |caps: &regex::Captures| {
            html_escape::decode_html_entities(&caps[1]).to_string()
        })
        .to_string();

    result = ESCAPE_JSON_RE
        .replace_all(&result, |caps: &regex::Captures| {
            serde_json::to_string(&caps[1]).unwrap_or_else(|_| caps[1].to_string())
        })
        .to_string();

    result
}
