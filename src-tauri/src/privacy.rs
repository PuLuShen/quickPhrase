use serde_json::Value;

/// 对日志中的内部 ID 做最小化展示：仅保留末四位及总长度。
pub(crate) fn redact_id(value: &str) -> String {
    let length = value.chars().count();
    if length == 0 {
        return "<empty>".to_string();
    }

    let suffix: String = if length > 4 {
        value
            .chars()
            .rev()
            .take(4)
            .collect::<String>()
            .chars()
            .rev()
            .collect()
    } else {
        String::new()
    };
    format!("***{}(len={})", suffix, length)
}

/// 返回 JSON 值的结构类型，不输出值本身。
pub(crate) fn json_value_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// 仅允许已知短语类型进入日志；未知输入统一记为 unknown。
pub(crate) fn safe_phrase_type(value: Option<&str>) -> &'static str {
    match value {
        Some("text") => "text",
        Some("image") => "image",
        Some("file") => "file",
        Some("key") => "key",
        Some("webpage") => "webpage",
        Some("application") => "application",
        Some(_) => "unknown",
        None => "none",
    }
}

/// 统计短语内容的字符数，不把正文写入日志。
pub(crate) fn content_text_length(values: &[Value]) -> usize {
    values
        .iter()
        .map(|value| match value {
            Value::String(text) => text.chars().count(),
            Value::Object(object) => object
                .get("text")
                .and_then(Value::as_str)
                .map(|text| text.chars().count())
                .unwrap_or(0),
            _ => 0,
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_ids_without_exposing_the_prefix() {
        assert_eq!(redact_id("12345678-abcd"), "***abcd(len=13)");
        assert_eq!(redact_id("abc"), "***(len=3)");
        assert_eq!(redact_id(""), "<empty>");
    }

    #[test]
    fn summarizes_content_without_returning_text() {
        let values = vec![
            Value::String("secret".to_string()),
            serde_json::json!({ "text": "private" }),
            Value::Bool(true),
        ];
        assert_eq!(content_text_length(&values), 13);
        assert_eq!(json_value_type(&values[2]), "bool");
    }

    #[test]
    fn only_logs_known_phrase_types() {
        assert_eq!(safe_phrase_type(Some("text")), "text");
        assert_eq!(safe_phrase_type(Some("private-value")), "unknown");
        assert_eq!(safe_phrase_type(None), "none");
    }
}
