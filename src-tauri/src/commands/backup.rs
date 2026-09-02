//! 备份管理命令：默认备份目录、备份文件列表、备份内容读取、备份删除
//!
//! 备份文件由前端 `autoBackup` 生成（quick_phrase_backup_YYYYMMDD_HHmmss.json）。
//! 默认备份目录为当前数据根目录下的 `backups` 文件夹（数据根目录默认是
//! exe 程序同级目录下的 QuickPhrase，可在设置中自定义）。

use serde::Serialize;
use tauri::State;
use crate::AppState;
use crate::config::{Category, PhraseItem};

#[tauri::command(rename_all = "camelCase")]
pub(crate) fn replace_user_content(categories: Vec<Category>, phrases: Vec<PhraseItem>, state: State<AppState>) -> Result<bool, String> {
    let mut manager = state.config_manager.lock().map_err(|_| "无法获取配置管理器锁".to_string())?;
    Ok(manager.replace_user_content(categories, phrases))
}

/// 备份文件信息
#[derive(Serialize)]
pub(crate) struct BackupFileInfo {
    pub(crate) name: String,
    pub(crate) path: String,
    pub(crate) size: u64,
    pub(crate) modified: Option<String>,
}

/// 获取默认备份目录路径（当前数据根目录/backups）
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn get_default_backup_dir(state: State<AppState>) -> Result<String, String> {
    let config_manager = state.config_manager.lock()
        .map_err(|e| { log::error!("获取配置管理器锁失败: {}", e); "无法获取配置管理器锁".to_string() })?;
    let dir = config_manager.backup_dir();
    drop(config_manager);
    Ok(dir.to_string_lossy().to_string())
}

/// 列出备份目录中的备份文件，按文件名降序（文件名含时间戳，最新在前）
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn list_backups(backup_dir: String) -> Result<Vec<BackupFileInfo>, String> {
    let dir = std::path::Path::new(&backup_dir);
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let entries = std::fs::read_dir(dir)
        .map_err(|e| {
            log::error!("读取备份目录失败: {}", e);
            format!("读取备份目录失败: {}", e)
        })?;

    let mut files = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("quick_phrase_backup_") || !name.ends_with(".json") {
            continue;
        }
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let modified = meta.modified().ok().map(|t| {
            let dt: chrono::DateTime<chrono::Local> = t.into();
            dt.format("%Y-%m-%d %H:%M:%S").to_string()
        });
        files.push(BackupFileInfo {
            name,
            path: path.to_string_lossy().to_string(),
            size: meta.len(),
            modified,
        });
    }

    files.sort_by(|a, b| b.name.cmp(&a.name));
    Ok(files)
}

/// 读取备份文件内容（仅允许读取符合备份命名规则的文件，防止任意文件读取）
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn read_backup(path: String) -> Result<String, String> {
    let name = std::path::Path::new(&path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    if !name.starts_with("quick_phrase_backup_") || !name.ends_with(".json") {
        log::warn!("read_backup 拒绝非法路径: path_length={}", path.chars().count());
        return Err("非法备份文件路径".to_string());
    }

    std::fs::read_to_string(&path)
        .map_err(|e| {
            log::error!("读取备份文件失败: {}", e);
            format!("读取备份文件失败: {}", e)
        })
}

/// 创建备份文件。备份只在用户明确执行清理或删除时移除。
/// 该命令替代前端 plugin-fs 的写文件/列目录/删除操作，
/// 使备份功能不再依赖 capabilities 的 fs 权限（可安全收紧权限）。
/// - file_name 必须符合 quick_phrase_backup_*.json 命名规则（防路径穿越与误写）
/// - backup_dir 允许任意路径（支持用户自定义数据目录）
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn create_backup(
    backup_dir: String,
    file_name: String,
    content: String,
) -> Result<bool, String> {
    // 校验文件名：必须以 quick_phrase_backup_ 开头、.json 结尾，且不含路径分隔符
    let name = std::path::Path::new(&file_name)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    if !name.starts_with("quick_phrase_backup_") || !name.ends_with(".json") || name != file_name {
        log::warn!(
            "create_backup 拒绝非法文件名: filename_length={}",
            file_name.chars().count()
        );
        return Err("非法备份文件名".to_string());
    }
    if content.len() > 50 * 1024 * 1024 {
        return Err("备份内容过大（超过 50MB 限制）".to_string());
    }

    let dir = std::path::Path::new(&backup_dir);
    std::fs::create_dir_all(dir).map_err(|e| {
        log::error!("create_backup 创建目录失败: {}", e);
        format!("创建备份目录失败: {}", e)
    })?;

    std::fs::write(dir.join(name), content).map_err(|e| {
        log::error!("create_backup 写入失败: {}", e);
        format!("写入备份文件失败: {}", e)
    })?;

    Ok(true)
}

/// 手动清理指定天数以前的应用备份，返回成功删除的文件数。
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn cleanup_backups(backup_dir: String, older_than_days: u64) -> Result<usize, String> {
    if older_than_days == 0 || older_than_days > 36_500 {
        return Err("清理天数超出允许范围".to_string());
    }
    let dir = std::path::Path::new(&backup_dir);
    if !dir.exists() {
        return Ok(0);
    }
    let cutoff = std::time::SystemTime::now()
        .checked_sub(std::time::Duration::from_secs(older_than_days * 24 * 60 * 60))
        .ok_or_else(|| "无法计算清理时间".to_string())?;
    let entries = std::fs::read_dir(dir).map_err(|e| format!("读取备份目录失败: {}", e))?;
    let mut deleted = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        let is_backup = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.starts_with("quick_phrase_backup_") && name.ends_with(".json"))
            .unwrap_or(false);
        if !is_backup {
            continue;
        }
        let is_old = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .map(|modified| modified < cutoff)
            .unwrap_or(false);
        if is_old {
            match std::fs::remove_file(&path) {
                Ok(()) => deleted += 1,
                Err(error) => log::warn!(
                    "清理备份失败: path_length={}, error_length={}",
                    path.to_string_lossy().chars().count(),
                    error.to_string().chars().count()
                ),
            }
        }
    }
    Ok(deleted)
}

/// 删除备份文件（仅允许删除符合备份命名规则的文件，防止误删任意文件）
#[tauri::command(rename_all = "camelCase")]
pub(crate) fn delete_backup(path: String) -> Result<bool, String> {
    let name = std::path::Path::new(&path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    if !name.starts_with("quick_phrase_backup_") || !name.ends_with(".json") {
        log::warn!("delete_backup 拒绝非法路径: path_length={}", path.chars().count());
        return Err("非法备份文件路径".to_string());
    }

    std::fs::remove_file(&path)
        .map(|_| true)
        .map_err(|e| {
            log::error!("删除备份文件失败: {}", e);
            format!("删除备份文件失败: {}", e)
        })
}
