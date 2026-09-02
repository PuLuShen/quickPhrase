//! 平台权限提升与自启动管理。
//!
//! 本模块封装了与操作系统权限相关的逻辑：
//! - Windows：检测/重启为管理员权限，并通过计划任务实现开机自启动（UAC 提升）。
//! - macOS / Linux：相关函数为空实现或返回成功，调用方在启动流程中应通过
//!   `#[cfg(target_os = "windows")]` 跳过 UAC 检查，避免在非 Windows 平台
//!   执行无意义的权限提升语义。
//!
//! 模块名 `privilege` 体现"权限提升"职责，而非局限于 Windows 的 admin 概念。

#[cfg(all(target_os = "windows", not(debug_assertions)))]
use std::{path::PathBuf, process::Command, ptr};

#[cfg(all(target_os = "windows", not(debug_assertions)))]
use std::os::windows::process::CommandExt;

#[cfg(all(target_os = "windows", not(debug_assertions)))]
use crate::startup::escape_xml;

#[cfg(all(target_os = "windows", not(debug_assertions)))]
const TASK_NAME: &str = "QuickPhrase";

#[cfg(all(target_os = "windows", not(debug_assertions)))]
pub fn is_running_as_admin() -> bool {
        use winapi::um::securitybaseapi::{AllocateAndInitializeSid, CheckTokenMembership, FreeSid};
        use winapi::um::winnt::{SECURITY_NT_AUTHORITY, SID_IDENTIFIER_AUTHORITY, PSID};

        // SAFETY: 调用 Win32 安全 API 检查当前进程令牌是否属于管理员组。
        // - AllocateAndInitializeSid 构造的 SID 通过 FreeSid 释放，无内存泄漏。
        // - CheckTokenMembership 仅读取令牌，不修改进程状态。
        // - 所有指针来自 Win32 API 返回值，符合其调用契约。
        unsafe {
            let mut authority = SID_IDENTIFIER_AUTHORITY { Value: SECURITY_NT_AUTHORITY };
            let mut admin_sid: PSID = ptr::null_mut();

            let result = AllocateAndInitializeSid(
                &mut authority,
                2,
                winapi::um::winnt::SECURITY_BUILTIN_DOMAIN_RID,
                winapi::um::winnt::DOMAIN_ALIAS_RID_ADMINS,
                0, 0, 0, 0, 0, 0,
                &mut admin_sid,
            );

            if result != 0 {
                let mut is_admin = 0i32;
                CheckTokenMembership(ptr::null_mut(), admin_sid, &mut is_admin);
                FreeSid(admin_sid);
                return is_admin != 0;
            }
        }
        false
}

#[cfg(all(target_os = "windows", not(debug_assertions)))]
pub fn restart_as_admin() -> ! {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use winapi::um::shellapi::ShellExecuteW;
    use winapi::um::winuser::SW_SHOWNORMAL;

    // 修复低优先级 #13：原 current_exe 失败时回退 PathBuf::from(".")，
    // 会导致 ShellExecuteW 以当前目录而非可执行文件重启，行为不可预测。
    // 现失败时记录错误并退出，避免以错误路径重启。
    let exe_path = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            log::error!("无法获取当前可执行文件路径，无法以管理员权限重启: {}", e);
            std::process::exit(1);
        }
    };
    let exe_path_wide: Vec<u16> = OsStr::new(&exe_path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let operation: Vec<u16> = OsStr::new("runas")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    // SAFETY: ShellExecuteW 是 Win32 API，参数均为以 null 结尾的宽字符串指针或 NULL。
    // - operation 指向 "runas" 宽字符串，触发 UAC 提升对话框。
    // - exe_path_wide 指向当前可执行文件的宽字符串路径。
    // - 其余参数为 NULL，使用默认行为。
    unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            operation.as_ptr(),
            exe_path_wide.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        );
    }

    std::process::exit(0);
}

#[cfg(all(target_os = "windows", not(debug_assertions)))]
pub fn get_exe_path() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg(all(target_os = "windows", not(debug_assertions)))]
pub fn check_scheduled_task() -> bool {
    let exe_path = get_exe_path();

    let result = Command::new("schtasks")
        .args(["/Query", "/TN", TASK_NAME, "/XML"])
        .creation_flags(0x08000000)
        .output();

    if let Ok(output) = result {
        if output.status.success() {
            let xml_output = String::from_utf16_lossy(
                &output.stdout.chunks_exact(2)
                    .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
                    .collect::<Vec<u16>>()
            ).to_lowercase();

            let exe_path_str = exe_path.to_string_lossy().to_lowercase();

            if xml_output.contains(&exe_path_str) {
                if xml_output.contains("<runlevel>highestavailable</runlevel>") {
                    return true;
                }
            }
        }
    }

    false
}

#[cfg(all(target_os = "windows", not(debug_assertions)))]
pub fn create_scheduled_task() -> bool {
    let exe_path = get_exe_path();

    let exe_path_string = exe_path.to_string_lossy().into_owned();
    let exe_path_escaped = escape_xml(&exe_path_string);

    let task_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>false</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT72H</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{}</Command>
    </Exec>
  </Actions>
</Task>"#,
        exe_path_escaped
    );

    let temp_dir = std::env::temp_dir();
    let temp_xml_path = temp_dir.join("quick_phrase_autostart.xml");

    let mut utf16_bytes: Vec<u8> = Vec::new();
    utf16_bytes.extend_from_slice(&[0xFF, 0xFE]);

    for c in task_xml.encode_utf16() {
        utf16_bytes.push((c & 0xFF) as u8);
        utf16_bytes.push((c >> 8) as u8);
    }

    if std::fs::write(&temp_xml_path, &utf16_bytes).is_err() {
        return false;
    }

    let _ = Command::new("schtasks")
        .args(["/Delete", "/TN", TASK_NAME, "/F"])
        .creation_flags(0x08000000)
        .output();

    let temp_xml_path_string = temp_xml_path.to_string_lossy().into_owned();
    let result = Command::new("schtasks")
        .args(["/Create", "/TN", TASK_NAME, "/XML", &temp_xml_path_string, "/F"])
        .creation_flags(0x08000000)
        .output();

    let _ = std::fs::remove_file(&temp_xml_path);

    result.map(|r| r.status.success()).unwrap_or(false)
}

#[cfg(target_os = "windows")]
pub fn ensure_admin_and_autostart() {
    #[cfg(all(target_os = "windows", not(debug_assertions)))]
    {
        // 管理员权限检查必须同步：非管理员需要重启进程，不能异步
        if !is_running_as_admin() {
            restart_as_admin();
        }

        // 计划任务检查/创建异步执行：schtasks 子进程启动耗时 200ms-1s，
        // 不阻塞应用启动。首次启动可能未创建计划任务，但下次启动会创建；
        // 后台线程通常 < 1s 完成，用户不会在启动后立即关机。
        std::thread::spawn(|| {
            if !check_scheduled_task() {
                if create_scheduled_task() {
                    log::info!("计划任务创建成功（后台）");
                } else {
                    log::warn!("计划任务创建失败（后台）");
                }
            }
        });
    }

    #[cfg(all(target_os = "windows", debug_assertions))]
    {
        log::info!("开发模式：跳过管理员权限检测和计划任务创建");
    }
}
