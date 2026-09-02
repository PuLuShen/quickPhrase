/// 输入验证错误类型
#[derive(Debug)]
pub enum ValidationError {
    /// 短语ID为空
    EmptyId,
    /// 短语名称过长
    NameTooLong,
    /// 短语内容过长
    ContentTooLong,
    /// 短语内容为空
    ContentEmpty,
    /// 用户数据不可用
    UserDataUnavailable,
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationError::EmptyId => write!(f, "短语ID不能为空"),
            ValidationError::NameTooLong => write!(f, "短语名称过长（最大1000字符）"),
            ValidationError::ContentTooLong => write!(f, "短语内容过长"),
            ValidationError::ContentEmpty => write!(f, "短语内容不能为空"),
            ValidationError::UserDataUnavailable => write!(f, "用户数据不可用，无法添加短语"),
        }
    }
}

impl std::error::Error for ValidationError {}

#[cfg(test)]
mod tests {
    use super::*;

    /// 每个变体的 Display 应返回非空的中文描述。
    #[test]
    fn test_validation_error_display_non_empty() {
        let cases = [
            ValidationError::EmptyId,
            ValidationError::NameTooLong,
            ValidationError::ContentTooLong,
            ValidationError::ContentEmpty,
            ValidationError::UserDataUnavailable,
        ];
        for err in cases.iter() {
            let s = err.to_string();
            assert!(!s.is_empty(), "Display 不应返回空字符串");
            assert!(s.chars().any(|c| !c.is_whitespace()), "Display 不应仅含空白");
        }
    }

    /// 不同变体的 Display 应返回不同字符串。
    #[test]
    fn test_validation_error_display_distinct() {
        let variants = [
            ValidationError::EmptyId.to_string(),
            ValidationError::NameTooLong.to_string(),
            ValidationError::ContentTooLong.to_string(),
            ValidationError::ContentEmpty.to_string(),
            ValidationError::UserDataUnavailable.to_string(),
        ];
        let unique_count = variants.iter().collect::<std::collections::HashSet<_>>().len();
        assert_eq!(unique_count, variants.len(), "所有变体的 Display 应互不相同");
    }

    /// EmptyId 应在描述中提及 ID。
    #[test]
    fn test_validation_error_empty_id_message() {
        let s = ValidationError::EmptyId.to_string();
        assert!(s.contains("ID"), "EmptyId 描述应包含 'ID'，实际: {}", s);
    }

    /// NameTooLong 应在描述中提及"过长"。
    #[test]
    fn test_validation_error_name_too_long_message() {
        let s = ValidationError::NameTooLong.to_string();
        assert!(s.contains("过长"), "NameTooLong 描述应包含 '过长'，实际: {}", s);
    }

    /// ContentTooLong 应在描述中提及"过长"。
    #[test]
    fn test_validation_error_content_too_long_message() {
        let s = ValidationError::ContentTooLong.to_string();
        assert!(s.contains("过长"), "ContentTooLong 描述应包含 '过长'，实际: {}", s);
    }

    /// ContentEmpty 应在描述中提及"为空"。
    #[test]
    fn test_validation_error_content_empty_message() {
        let s = ValidationError::ContentEmpty.to_string();
        assert!(s.contains("为空") || s.contains("不能为空"), "ContentEmpty 描述应提及为空，实际: {}", s);
    }

    /// UserDataUnavailable 应在描述中提及"用户"。
    #[test]
    fn test_validation_error_user_data_unavailable_message() {
        let s = ValidationError::UserDataUnavailable.to_string();
        assert!(s.contains("用户"), "UserDataUnavailable 描述应提及用户，实际: {}", s);
    }

    /// NameTooLong 应提及长度上限（1000）。
    #[test]
    fn test_validation_error_name_too_long_mentions_max() {
        let s = ValidationError::NameTooLong.to_string();
        assert!(s.contains("1000"), "NameTooLong 描述应提及 1000 上限，实际: {}", s);
    }

    /// ValidationError: Debug 实现不应 panic。
    #[test]
    fn test_validation_error_debug_format() {
        let err = ValidationError::EmptyId;
        let s = format!("{:?}", err);
        assert!(s.contains("EmptyId"), "Debug 应包含变体名，实际: {}", s);
    }

    /// ValidationError 应实现 std::error::Error（可用于 ? 转换）。
    #[test]
    fn test_validation_error_implements_error_trait() {
        fn accept_error<E: std::error::Error>(_e: E) {}
        accept_error(ValidationError::EmptyId);
    }

    /// ValidationError 应能被 Box<dyn std::error::Error>。
    #[test]
    fn test_validation_error_can_be_boxed() {
        let boxed: Box<dyn std::error::Error> = Box::new(ValidationError::ContentEmpty);
        assert_eq!(boxed.to_string(), ValidationError::ContentEmpty.to_string());
    }
}

