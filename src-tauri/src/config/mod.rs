//! 配置模块
//!
//! 该模块承载配置文件读写、数据模型、输入校验、热键归一化等多重职责。
//! 为避免单文件过大（原始 config.rs 约 1501 行），按职责拆分为子模块：
//!
//! - [`error`]：`ConfigError` 错误类型
//! - [`validation`]：`ValidationError` 输入校验错误类型
//! - [`models`]：数据结构定义（`ContentItem`/`PhraseItem`/`Category`/`UserData`/`Config`/
//!   `Hotkey`/`HotkeyType`/`HotkeyConfig`/`PhraseType` 等）及默认值函数
//! - [`hotkey`]：`normalize_hotkey` 等热键相关函数
//! - [`manager`]：`ConfigManager` struct 及其实现
//!
//! 通过 `pub use` 在本模块重新导出所有公共类型和函数，
//! 确保外部代码 `use crate::config::ConfigManager`、`use crate::config::PhraseItem`
//! 等引用路径保持不变。

pub mod error;
pub mod hotkey;
pub mod manager;
pub mod models;
pub mod paths;
pub mod validation;

// 重新导出公共 API，保证外部引用路径不变
// 注意：部分类型当前可能未在 crate 内通过 `use crate::config::XXX` 直接引用，
// 但作为原 config.rs 中的公共 API（如 ConfigError/ValidationError/Config 等），
// 必须保持 `crate::config::XXX` 路径可用以兼容潜在的外部使用。
#[allow(unused_imports)]
pub use error::ConfigError;
#[allow(unused_imports)]
pub use hotkey::normalize_hotkey;
#[allow(unused_imports)]
pub use manager::ConfigManager;
#[allow(unused_imports)]
pub use models::{
    default_after_execute_delay, Category, Config, ContentItem, HotkeyConfig, HotkeyType,
    PhraseItem, PhraseType, UserData,
};
#[allow(unused_imports)]
pub use validation::ValidationError;
