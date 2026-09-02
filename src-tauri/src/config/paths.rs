//! 数据目录解析与迁移
//!
//! 统一数据路径：config.json、backups/、logs/、认证数据默认都放在
//! **exe 程序同级目录下的 QuickPhrase 文件夹**（`<exe_dir>/QuickPhrase`）。
//! 用户可在设置中自定义数据根目录（`UserData.data_path`），
//! 自定义后所有数据文件跟随新目录。

use std::path::PathBuf;

/// 默认数据根目录：exe 程序同级目录下的 QuickPhrase 文件夹
pub fn default_data_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let dir = parent.join("QuickPhrase");
            if !dir.as_os_str().is_empty() {
                return dir;
            }
        }
    }
    // fallback：本地数据目录（开发/调试等 current_exe 不可用场景）
    dirs::data_local_dir()
        .map(|d| d.join("QuickPhrase"))
        .unwrap_or_else(|| PathBuf::from("QuickPhrase"))
}

/// 旧版数据目录（`%LOCALAPPDATA%\QuickPhrase`），用于首次迁移
pub fn legacy_data_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join("QuickPhrase"))
}

/// 从指定 config.json 中读取当前用户配置的自定义数据路径（data_path）
pub fn read_custom_data_path(config_path: &std::path::Path) -> Option<String> {
    if !config_path.exists() {
        return None;
    }
    let content = std::fs::read_to_string(config_path).ok()?;
    let config: serde_json::Value = serde_json::from_str(&content).ok()?;

    let users = config.get("users")?.as_array()?;
    let current_user_id = config
        .get("current_user_id")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let find_user = |user: &serde_json::Value| -> Option<String> {
        let data_path = user.get("data_path").and_then(|v| v.as_str())?;
        if data_path.is_empty() {
            return None;
        }
        Some(data_path.to_string())
    };

    // 优先匹配当前用户
    if let Some(uid) = &current_user_id {
        for user in users {
            if user.get("user_id").and_then(|v| v.as_str()) == Some(uid.as_str()) {
                if let Some(dp) = find_user(user) {
                    return Some(dp);
                }
            }
        }
    }
    // 否则取第一个配置了 data_path 的用户
    users.iter().find_map(find_user)
}

/// 将旧版数据目录中的文件迁移到新数据目录（仅当新目录尚无 config.json 时执行）
pub fn migrate_legacy_data() -> PathBuf {
    let target = default_data_dir();
    if target.join("config.json").exists() {
        return target;
    }
    let Some(legacy) = legacy_data_dir() else {
        return target;
    };
    if legacy == target || !legacy.join("config.json").exists() {
        return target;
    }

    log::info!(
        "检测到旧版数据目录，开始迁移: source_path_length={}, target_path_length={}",
        legacy.to_string_lossy().chars().count(),
        target.to_string_lossy().chars().count()
    );
    if std::fs::create_dir_all(&target).is_ok() {
        // 复制 config.json
        let _ = std::fs::copy(legacy.join("config.json"), target.join("config.json"));

        // 复制 backups 目录
        let legacy_backups = legacy.join("backups");
        if legacy_backups.exists() {
            let target_backups = target.join("backups");
            if std::fs::create_dir_all(&target_backups).is_ok() {
                if let Ok(entries) = std::fs::read_dir(&legacy_backups) {
                    for entry in entries.flatten() {
                        let _ = std::fs::copy(entry.path(), target_backups.join(entry.file_name()));
                    }
                }
            }
        }

        // 复制认证/其他数据文件（json/key/dat 等）
        if let Ok(entries) = std::fs::read_dir(&legacy) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let name_str = name.to_string_lossy().to_string();
                if name_str.ends_with(".json") || name_str.ends_with(".key") || name_str.ends_with(".dat") {
                    let _ = std::fs::copy(entry.path(), target.join(name));
                }
            }
        }
    }
    target
}

/// 解析最终生效的数据根目录（跟随 config.json 中配置的 data_path，最多迭代 3 层）
#[allow(dead_code)]
pub fn resolve_data_dir() -> PathBuf {
    let mut current = migrate_legacy_data();
    for _ in 0..3 {
        let config_path = current.join("config.json");
        match read_custom_data_path(&config_path) {
            Some(custom) if !custom.is_empty() => {
                let custom_dir = PathBuf::from(custom);
                if custom_dir == current {
                    break;
                }
                current = custom_dir;
            }
            _ => break,
        }
    }
    current
}
