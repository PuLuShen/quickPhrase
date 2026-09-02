use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;
use crate::privacy::json_value_type;

/// 本地用户ID常量
pub(crate) const LOCAL_USER_ID: &str = "__local__";

/// 默认执行后延迟（毫秒）
pub fn default_after_execute_delay() -> u64 {
    100
}

/// 默认窗口不透明度
fn default_window_opacity() -> f64 {
    1.0
}

fn default_daily_quote() -> String {
    "天地尚无停息，日月且有盈亏，况区区人世，能事事圆满而时时暇逸乎？只是向忙里偷闲，遇缺处知足，则操纵在我，作息自如……。\n---\n生命的每一刻都是走出旧路的新起点，就在此时此地，这一刻就是我的新起点。".to_string()
}

/// 默认主题
fn default_theme() -> String {
    "dark".to_string()
}

/// 默认语言
fn default_language() -> String {
    "zh_CN".to_string()
}

/// 默认密码长度
fn default_password_length() -> i32 {
    16
}

/// 默认布尔值（true）
fn default_true() -> bool {
    true
}

/// 默认热键
fn default_hotkey() -> String {
    "ctrl+alt+z".to_string()
}

/// 默认短语类型字符串
fn default_phrase_type() -> String {
    "text".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentItem {
    pub text: String,
    #[serde(default)]
    pub after_execute_phrase_id: Option<String>,
    #[serde(default = "default_after_execute_delay")]
    pub after_execute_delay: u64,
}

impl Default for ContentItem {
    fn default() -> Self {
        ContentItem {
            text: String::new(),
            after_execute_phrase_id: None,
            after_execute_delay: default_after_execute_delay(),
        }
    }
}

/// 自定义反序列化函数：兼容字符串、字符串数组、对象数组等多种历史格式
fn deserialize_content<'de, D>(deserializer: D) -> Result<Vec<ContentItem>, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::{self, Visitor, SeqAccess};

    struct ContentVisitor;

    impl<'de> Visitor<'de> for ContentVisitor {
        type Value = Vec<ContentItem>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a string, a list of strings, or a list of content item objects")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(vec![ContentItem {
                text: value.to_string(),
                after_execute_phrase_id: None,
                after_execute_delay: default_after_execute_delay(),
            }])
        }

        fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(vec![ContentItem {
                text: value,
                after_execute_phrase_id: None,
                after_execute_delay: default_after_execute_delay(),
            }])
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let mut result = Vec::new();

            while let Some(item) = seq.next_element::<serde_json::Value>()? {
                if let Some(s) = item.as_str() {
                    result.push(ContentItem {
                        text: s.to_string(),
                        after_execute_phrase_id: None,
                        after_execute_delay: default_after_execute_delay(),
                    });
                } else if item.is_object() {
                    let text = item.get("text")
                        .and_then(|v| v.as_str())
                        .or_else(|| item.get("value").and_then(|v| v.as_str()))
                        .unwrap_or("")
                        .to_string();
                    let after_execute_phrase_id = item.get("after_execute_phrase_id")
                        .or_else(|| item.get("afterExecutePhraseId"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    let after_execute_delay = item.get("after_execute_delay")
                        .or_else(|| item.get("afterExecuteDelay"))
                        .and_then(|v| v.as_u64())
                        .unwrap_or_else(default_after_execute_delay);

                    result.push(ContentItem {
                        text,
                        after_execute_phrase_id,
                        after_execute_delay,
                    });
                } else {
                    // 无法识别的元素直接跳过，避免填充空 default 污染数据；
                    // 后续 `if result.is_empty()` 兜底会保证至少一个默认条目。
                    log::warn!(
                        "无法识别的 content 元素，已跳过: value_type={}, serialized_length={}",
                        json_value_type(&item),
                        item.to_string().chars().count()
                    );
                }
            }

            if result.is_empty() {
                result.push(ContentItem::default());
            }

            Ok(result)
        }
    }

    deserializer.deserialize_any(ContentVisitor)
}

/// 短语类型枚举
///
/// 表示短语的实际类型。仅包含支持的固定取值，
/// 便于在匹配分发逻辑中使用类型安全的枚举而非裸字符串。
///
/// 注意：`PhraseItem.r#type` 字段仍保留为 `String` 类型以兼容外部代码
/// （如 `lib.rs` 直接将其传给 `output_phrase(&str, ...)`）。
/// 内部代码可通过 `PhraseItem::phrase_type()` 辅助方法获取 `Option<PhraseType>`。
///
/// 注：当前 crate 内尚无调用方使用此类型（采用保留 String 的安全方案），
/// 此处作为公共 API 提供以便后续重构逐步替换裸字符串比较。
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhraseType {
    /// 纯文本短语
    Text,
    /// 图片短语
    Image,
    /// 文件短语
    File,
    /// 按键序列短语
    Key,
    /// 网页短语
    Webpage,
    /// 应用程序启动短语
    Application,
}

#[allow(dead_code)]
impl PhraseType {
    /// 从字符串解析为 `PhraseType`，无法识别时返回 `None`
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "text" => Some(PhraseType::Text),
            "image" => Some(PhraseType::Image),
            "file" => Some(PhraseType::File),
            "key" => Some(PhraseType::Key),
            "webpage" => Some(PhraseType::Webpage),
            "application" => Some(PhraseType::Application),
            _ => None,
        }
    }

    /// 转换为静态字符串
    pub fn as_str(&self) -> &'static str {
        match self {
            PhraseType::Text => "text",
            PhraseType::Image => "image",
            PhraseType::File => "file",
            PhraseType::Key => "key",
            PhraseType::Webpage => "webpage",
            PhraseType::Application => "application",
        }
    }
}

impl std::fmt::Display for PhraseType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for PhraseType {
    /// 不安全的转换：未知字符串会被映射为 `PhraseType::Text`
    /// 如需区分未知值，请使用 `PhraseType::from_str`
    fn from(s: &str) -> Self {
        Self::from_str(s).unwrap_or(PhraseType::Text)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhraseItem {
    pub id: String,
    pub name: String,
    #[serde(deserialize_with = "deserialize_content")]
    pub content: Vec<ContentItem>,
    #[serde(default)]
    pub category_id: String,
    #[serde(default)]
    pub category_ids: Vec<String>,
    #[serde(default)]
    pub default_output_index: Option<i32>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default = "default_phrase_type")]
    pub r#type: String,
    #[serde(default)]
    pub order: i32,
    #[serde(default)]
    pub after_execute_phrase_id: Option<String>,
    #[serde(default)]
    pub after_execute_delay: Option<u64>,
    #[serde(default)]
    pub shortcut: Option<String>,
    #[serde(default)]
    pub is_basic_mode: Option<bool>,
}

impl PhraseItem {
    pub fn new(name: String, content: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            content: vec![ContentItem {
                text: content,
                after_execute_phrase_id: None,
                after_execute_delay: default_after_execute_delay(),
            }],
            category_id: String::new(),
            category_ids: Vec::new(),
            default_output_index: None,
            hidden: false,
            r#type: "text".to_string(),
            order: 0,
            after_execute_phrase_id: None,
            after_execute_delay: None,
            shortcut: None,
            is_basic_mode: Some(true),
        }
    }

    /// 获取短语类型的枚举形式
    ///
    /// 当 `r#type` 字段为已知值（text/image/file/key/webpage/application）时返回 `Some`，
    /// 否则返回 `None`，便于调用方对未知类型做兜底处理。
    ///
    /// 注：当前 crate 内尚无调用方（采用保留 String 的安全方案），
    /// 此处作为公共 API 提供以便后续重构逐步替换裸字符串比较。
    #[allow(dead_code)]
    pub fn phrase_type(&self) -> Option<PhraseType> {
        PhraseType::from_str(&self.r#type)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub order: i32,
}

impl Category {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            order: 0,
        }
    }
}

/// 快捷键类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum HotkeyType {
    /// 键盘快捷键
    Keyboard,
    /// 鼠标中键
    MouseMiddle,
}

/// 快捷键配置项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    /// 快捷键唯一标识
    pub id: String,
    /// 快捷键类型
    #[serde(rename = "type")]
    pub hotkey_type: HotkeyType,
    /// 快捷键字符串（键盘快捷键）或标识（鼠标按键）
    pub key: String,
    /// 是否启用
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 显示名称（可选）
    #[serde(default)]
    pub name: Option<String>,
}

impl HotkeyConfig {
    /// 创建键盘快捷键配置
    pub fn keyboard(key: String, name: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            hotkey_type: HotkeyType::Keyboard,
            key,
            enabled: true,
            name,
        }
    }

    /// 创建鼠标中键配置
    pub fn mouse_middle() -> Self {
        Self {
            id: "mouse_middle".to_string(),
            hotkey_type: HotkeyType::MouseMiddle,
            key: "middle".to_string(),
            enabled: true,
            name: Some("鼠标中键".to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserData {
    pub user_id: String,
    pub username: String,
    pub email: String,
    #[serde(default)]
    pub phrases: Vec<PhraseItem>,
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default = "default_theme")]
    pub theme_name: String,
    #[serde(default)]
    pub keep_window_open: bool,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_password_length")]
    pub password_length: i32,
    #[serde(default = "default_true")]
    pub password_uppercase: bool,
    #[serde(default = "default_true")]
    pub password_lowercase: bool,
    #[serde(default = "default_true")]
    pub password_digits: bool,
    #[serde(default = "default_true")]
    pub password_symbols: bool,
    #[serde(default)]
    pub password_exclude_chars: String,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    /// 多快捷键配置（新字段）
    #[serde(default)]
    pub hotkeys: Vec<HotkeyConfig>,
    #[serde(default = "default_true")]
    pub use_clipboard_output: bool,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default = "default_window_opacity")]
    pub window_opacity: f64,
    #[serde(default)]
    pub default_category_id: String,
    #[serde(default)]
    pub backup_path: String,
    /// 自定义数据根目录（config/backups/logs/auth 等数据的存放位置）。
    /// 空字符串表示使用默认数据目录（exe 程序同级目录下的 QuickPhrase 文件夹）。
    #[serde(default)]
    pub data_path: String,
    /// 主窗口标题栏下方显示的每日语录；空字符串表示隐藏公告栏。
    #[serde(default = "default_daily_quote")]
    pub daily_quote: String,
}

impl UserData {
    pub fn new_local() -> Self {
        Self {
            user_id: LOCAL_USER_ID.to_string(),
            username: "本地用户".to_string(),
            email: String::new(),
            phrases: Vec::new(),
            categories: Vec::new(),
            theme_name: "dark".to_string(),
            keep_window_open: false,
            language: "zh_CN".to_string(),
            password_length: 16,
            password_uppercase: true,
            password_lowercase: true,
            password_digits: true,
            password_symbols: true,
            password_exclude_chars: String::new(),
            hotkey: "ctrl+alt+z".to_string(),
            hotkeys: vec![
                HotkeyConfig::keyboard("ctrl+alt+z".to_string(), Some("默认快捷键".to_string())),
                HotkeyConfig::mouse_middle(),
            ],
            use_clipboard_output: true,
            auto_start: false,
            window_opacity: 1.0,
            default_category_id: "favorite".to_string(),
            backup_path: String::new(),
            data_path: String::new(),
            daily_quote: default_daily_quote(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub users: Vec<UserData>,
    pub current_user_id: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: Some(crate::migration::CURRENT_VERSION.to_string()),
            users: Vec::new(),
            current_user_id: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== PhraseType 枚举测试 ==========

    #[test]
    fn test_phrase_type_from_str_known() {
        assert_eq!(PhraseType::from_str("text"), Some(PhraseType::Text));
        assert_eq!(PhraseType::from_str("image"), Some(PhraseType::Image));
        assert_eq!(PhraseType::from_str("file"), Some(PhraseType::File));
        assert_eq!(PhraseType::from_str("key"), Some(PhraseType::Key));
        assert_eq!(PhraseType::from_str("webpage"), Some(PhraseType::Webpage));
        assert_eq!(
            PhraseType::from_str("application"),
            Some(PhraseType::Application)
        );
    }

    #[test]
    fn test_phrase_type_from_str_unknown() {
        assert_eq!(PhraseType::from_str("unknown"), None);
        assert_eq!(PhraseType::from_str(""), None);
        assert_eq!(PhraseType::from_str("TEXT"), None);
    }

    #[test]
    fn test_phrase_type_as_str() {
        assert_eq!(PhraseType::Text.as_str(), "text");
        assert_eq!(PhraseType::Image.as_str(), "image");
        assert_eq!(PhraseType::File.as_str(), "file");
        assert_eq!(PhraseType::Key.as_str(), "key");
        assert_eq!(PhraseType::Webpage.as_str(), "webpage");
        assert_eq!(PhraseType::Application.as_str(), "application");
    }

    #[test]
    fn test_phrase_type_from_str_roundtrip() {
        let variants = [
            PhraseType::Text,
            PhraseType::Image,
            PhraseType::File,
            PhraseType::Key,
            PhraseType::Webpage,
            PhraseType::Application,
        ];
        for variant in &variants {
            let s = variant.as_str();
            assert_eq!(PhraseType::from_str(s), Some(variant.clone()));
        }
    }

    #[test]
    fn test_phrase_type_from_known_str() {
        let pt: PhraseType = "text".into();
        assert_eq!(pt, PhraseType::Text);
    }

    #[test]
    fn test_phrase_type_from_unknown_str_falls_back_to_text() {
        let pt: PhraseType = "unknown_type".into();
        assert_eq!(pt, PhraseType::Text);
    }

    #[test]
    fn test_phrase_type_display() {
        assert_eq!(format!("{}", PhraseType::Text), "text");
        assert_eq!(format!("{}", PhraseType::Image), "image");
        assert_eq!(format!("{}", PhraseType::Application), "application");
    }

    #[test]
    fn test_phrase_type_serde_serialize() {
        let json = serde_json::to_string(&PhraseType::Text).unwrap();
        assert_eq!(json, "\"text\"");
        let json = serde_json::to_string(&PhraseType::Image).unwrap();
        assert_eq!(json, "\"image\"");
    }

    #[test]
    fn test_phrase_type_serde_deserialize() {
        let pt: PhraseType = serde_json::from_str("\"image\"").unwrap();
        assert_eq!(pt, PhraseType::Image);
        let pt: PhraseType = serde_json::from_str("\"application\"").unwrap();
        assert_eq!(pt, PhraseType::Application);
    }

    // ========== ContentItem 测试 ==========

    #[test]
    fn test_content_item_default() {
        let item = ContentItem::default();
        assert_eq!(item.text, "");
        assert_eq!(item.after_execute_phrase_id, None);
        assert_eq!(item.after_execute_delay, 100);
    }

    // ========== PhraseItem 测试 ==========

    #[test]
    fn test_phrase_item_new() {
        let item = PhraseItem::new("test".to_string(), "hello".to_string());
        assert_eq!(item.name, "test");
        assert_eq!(item.content.len(), 1);
        assert_eq!(item.content[0].text, "hello");
        assert_eq!(item.r#type, "text");
        assert_eq!(item.order, 0);
        assert!(!item.id.is_empty());
    }

    #[test]
    fn test_phrase_item_phrase_type_known() {
        let mut item = PhraseItem::new("t".to_string(), "c".to_string());
        assert_eq!(item.phrase_type(), Some(PhraseType::Text));
        item.r#type = "image".to_string();
        assert_eq!(item.phrase_type(), Some(PhraseType::Image));
    }

    #[test]
    fn test_phrase_item_phrase_type_unknown() {
        let mut item = PhraseItem::new("t".to_string(), "c".to_string());
        item.r#type = "unknown_type".to_string();
        assert_eq!(item.phrase_type(), None);
    }

    #[test]
    fn test_phrase_item_deserialize_string_content() {
        let json = r#"{"id":"x","name":"n","content":"hello"}"#;
        let item: PhraseItem = serde_json::from_str(json).unwrap();
        assert_eq!(item.content.len(), 1);
        assert_eq!(item.content[0].text, "hello");
    }

    #[test]
    fn test_phrase_item_deserialize_string_array_content() {
        let json = r#"{"id":"x","name":"n","content":["a","b"]}"#;
        let item: PhraseItem = serde_json::from_str(json).unwrap();
        assert_eq!(item.content.len(), 2);
        assert_eq!(item.content[0].text, "a");
        assert_eq!(item.content[1].text, "b");
    }

    #[test]
    fn test_phrase_item_deserialize_object_array_content() {
        let json = r#"{"id":"x","name":"n","content":[{"text":"obj"}]}"#;
        let item: PhraseItem = serde_json::from_str(json).unwrap();
        assert_eq!(item.content.len(), 1);
        assert_eq!(item.content[0].text, "obj");
    }

    #[test]
    fn test_phrase_item_deserialize_empty_array_content() {
        let json = r#"{"id":"x","name":"n","content":[]}"#;
        let item: PhraseItem = serde_json::from_str(json).unwrap();
        // 空数组应回退为一个默认条目
        assert_eq!(item.content.len(), 1);
        assert_eq!(item.content[0].text, "");
    }

    // ========== Category 测试 ==========

    #[test]
    fn test_category_new() {
        let cat = Category::new("mycat".to_string());
        assert_eq!(cat.name, "mycat");
        assert_eq!(cat.order, 0);
        assert!(!cat.id.is_empty());
    }

    // ========== HotkeyConfig 测试 ==========

    #[test]
    fn test_hotkey_config_keyboard() {
        let hk = HotkeyConfig::keyboard("ctrl+a".to_string(), Some("test".to_string()));
        assert_eq!(hk.hotkey_type, HotkeyType::Keyboard);
        assert_eq!(hk.key, "ctrl+a");
        assert!(hk.enabled);
        assert_eq!(hk.name, Some("test".to_string()));
        assert!(!hk.id.is_empty());
    }

    #[test]
    fn test_hotkey_config_mouse_middle() {
        let hk = HotkeyConfig::mouse_middle();
        assert_eq!(hk.hotkey_type, HotkeyType::MouseMiddle);
        assert_eq!(hk.key, "middle");
        assert!(hk.enabled);
        assert_eq!(hk.id, "mouse_middle");
        assert_eq!(hk.name, Some("鼠标中键".to_string()));
    }

    // ========== UserData 测试 ==========

    #[test]
    fn test_user_data_new_local() {
        let ud = UserData::new_local();
        assert_eq!(ud.user_id, "__local__");
        assert_eq!(ud.username, "本地用户");
        assert_eq!(ud.language, "zh_CN");
        assert_eq!(ud.password_length, 16);
        assert_eq!(ud.hotkey, "ctrl+alt+z");
        assert_eq!(ud.window_opacity, 1.0);
        assert_eq!(ud.hotkeys.len(), 2);
        assert!(ud.use_clipboard_output);
    }

    // ========== Config 测试 ==========

    #[test]
    fn test_config_default() {
        let cfg = Config::default();
        assert!(cfg.users.is_empty());
        assert_eq!(cfg.current_user_id, None);
        assert!(cfg.version.is_some());
    }
}
