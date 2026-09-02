/// 配置操作错误类型
#[derive(Debug)]
pub enum ConfigError {
    /// IO 错误（文件读写、目录创建等）
    IoError(std::io::Error),
    /// 序列化/反序列化错误
    #[allow(dead_code)]
    SerializationError(serde_json::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::IoError(e) => write!(f, "IO 错误: {}", e),
            ConfigError::SerializationError(e) => write!(f, "序列化错误: {}", e),
        }
    }
}

impl std::error::Error for ConfigError {}
