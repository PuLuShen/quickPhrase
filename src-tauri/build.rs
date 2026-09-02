// 构建脚本
//
// TODO: 此处可注入构建信息（如 git hash、构建时间、构建机器等）作为环境变量，
//       供代码在编译期通过 env! / option_env! 读取，用于诊断和版本追踪。
//       例如：
//         println!("cargo:rustc-env=BUILD_GIT_HASH={}", git_hash);
//         println!("cargo:rustc-env=BUILD_TIMESTAMP={}", timestamp);
fn main() {
    tauri_build::build()
}
