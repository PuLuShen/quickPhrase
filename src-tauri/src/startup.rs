/// 对字符串进行 XML 转义，防止 XML 注入攻击
/// 供 privilege.rs 的 Windows 计划任务创建使用；该路径当前未启用，故标注允许 dead code
#[allow(dead_code)]
pub fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
     .replace('<', "&lt;")
     .replace('>', "&gt;")
     .replace('"', "&quot;")
     .replace('\'', "&apos;")
}
