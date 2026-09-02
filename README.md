# QuickPhrase（快捷短语）

QuickPhrase 是一款面向 Windows 的开源桌面效率工具，用于管理和快速输出常用文本、图片、文件、网页与应用入口。通过全局快捷键唤出窗口后，可以搜索短语并将内容输出到当前光标位置。

项目主页：<https://github.com/PuLuShen/quickPhrase>

> 当前代码是基于 Rust、Vue 3 和 Tauri 2 的 2.0 重写版本。仓库早期提交中的 Python 1.x 代码仅作为历史版本保留。

## 功能

- 短语的创建、编辑、删除、排序、分类与批量管理
- 全局快捷键唤出、系统托盘和单实例运行
- 文本、图片、文件、网页、应用和按键序列等内容类型
- 使用键盘模拟或剪贴板粘贴向当前窗口输出内容
- 日期、时间、UUID、随机值、剪贴板等动态变量
- 短语链式执行及可配置延迟
- JSON、XML、文本比较和密码生成等辅助工具
- JSON/CSV 数据导入导出，以及本地备份、恢复和清理
- 深浅主题和多语言界面

## 隐私与数据所有权

QuickPhrase 默认在本地运行。短语、分类、设置、备份和日志存放在可执行文件同级的 `QuickPhrase` 目录中，用户也可以在设置中选择其他数据目录。

这些数据由用户创建并归用户所有。项目不会因为采用开源许可证而取得用户短语、导出文件或备份内容的所有权。用户可以随时：

- 在应用中查看、编辑和复制自己的数据；
- 批量复制或导出数据；
- 备份、迁移或删除本地数据目录；
- 在不依赖在线账号的情况下使用自己的数据。

### 重要安全说明

当前版本的 `config.json`、导出文件和备份文件是明文 JSON。界面中的“隐藏内容”只负责遮挡显示，**不等于加密**。在磁盘加密功能完成之前，请不要把登录密码、私钥、访问令牌等高敏感信息当作普通短语长期保存。

应用可能临时使用系统剪贴板完成输出。剪贴板内容可能被其他本地程序或剪贴板历史功能读取；处理敏感数据时，请同时留意操作系统和第三方剪贴板工具的设置。

当前版本没有云同步功能，也不会宣称本地明文数据已经过加密保护。

## 数据目录

默认目录结构：

```text
<QuickPhrase 可执行文件所在目录>/QuickPhrase/
├── config.json
├── backups/
└── logs/
```

在开发或无法确定可执行文件目录的情况下，程序会回退到系统本地数据目录。旧版本位于 `%LOCALAPPDATA%\QuickPhrase` 的数据会在符合迁移条件时复制到新目录。修改自定义数据目录后需要重启应用。

不要把真实的 `config.json`、备份或日志提交到公开仓库。本项目的 `.gitignore` 已忽略这些常见运行时文件，但提交前仍应检查暂存区。

## 技术栈

- 桌面框架：Tauri 2
- 后端：Rust
- 前端：Vue 3、Vite、UnoCSS、Pinia、reka-ui
- 全局快捷键：`tauri-plugin-global-shortcut`
- 剪贴板与输入模拟：`arboard`、`enigo`
- 数据格式：JSON

## 项目结构

```text
.
├── src/                         # Vue 前端
│   ├── components/              # 页面组件、对话框和基础 UI
│   ├── composables/             # 可复用状态与交互逻辑
│   ├── i18n/                    # 多语言资源
│   ├── styles/                  # 全局样式与主题
│   ├── utils/                   # 导入导出、校验和格式化工具
│   └── views/                   # 扩展工具视图
├── src-tauri/
│   ├── src/commands/            # 前端可调用的 Tauri 命令
│   ├── src/config/              # 数据模型、持久化和路径管理
│   ├── src/output/              # 文本、媒体和动态变量输出
│   ├── capabilities/            # Tauri 权限配置
│   ├── Cargo.toml
│   └── tauri.conf.json
├── scripts/                     # 检查和维护脚本
├── package.json
└── package-lock.json
```

## 开发环境

建议准备：

- Node.js 20 或更新的 LTS 版本
- Rust 1.77.2 或更新的稳定版本
- Windows WebView2 Runtime
- 包含 C++ 桌面开发工具的 Visual Studio Build Tools

依赖统一从 npm 官方 registry 安装，项目根目录的 `.npmrc` 会固定该来源。

```powershell
npm ci
npm run tauri:dev
```

只启动前端开发服务器：

```powershell
npm run dev
```

## 构建

```powershell
npm run tauri:build
```

当前 `bundle.active` 为 `false`，默认生成可执行文件而不创建安装包。Windows 发布产物通常位于：

```text
src-tauri/target/release/quick-phrase-tauri.exe
```

## 质量检查

```powershell
npm run lint
npm run test
node scripts/check_i18n.js
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

提交代码前建议额外确认：

```powershell
git status --short
git diff --cached
npm audit
```

## 安全问题

如果发现可能导致数据泄露、任意文件读写、命令执行或权限提升的问题，请不要先在公开 Issue 中粘贴利用细节或真实用户数据。可以先通过 GitHub 仓库所有者可用的私密联系方式报告；确认不涉及敏感信息后，再创建公开 Issue 讨论修复。

## 参与贡献

欢迎通过 Issue 或 Pull Request 参与。提交前请确保：

- 不包含个人配置、真实短语、日志、备份、密钥或构建产物；
- 新功能同步更新测试、国际化文案和安全说明；
- 涉及文件系统、剪贴板、网络或权限提升的改动说明其边界和用户影响；
- `npm run lint`、Rust 测试和相关脚本能够通过。

## 许可证

项目源代码使用 [MIT License](./LICENSE)。该许可证仅适用于项目代码，不改变用户对其自行创建、导入、复制、备份或导出的数据所享有的权利。
