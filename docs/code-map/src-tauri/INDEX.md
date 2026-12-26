# 代码详细索引：src-tauri

覆盖范围：`src-tauri/` 下的 Tauri 配置、权限、构建脚本与 Rust 源码入口。上级：[代码总索引](../INDEX.md)。

## 配置与构建

- `src-tauri/Cargo.toml` —— Rust 包、库类型、Tauri 2/插件/网络/序列化/时间/UUID 与 Windows Shell 启动依赖（含更新器插件；影响后端编译、权限与系统能力）
- `src-tauri/Cargo.lock` —— Rust 依赖锁定文件（影响构建可复现性；不手改）
- `src-tauri/build.rs` —— 调用 `tauri_build::build()` 生成构建上下文（影响 Tauri 构建）
- `src-tauri/tauri.conf.json` —— 产品名、版本、标识、Vite 联动、主窗口默认尺寸/隐藏状态、CSP、NSIS perMachine 安装、简体中文语言页与官方更新器配置（影响桌面应用行为与打包）
- `src-tauri/nsis/installer.nsi` —— 基于 Tauri CLI 2.11.2 的自定义 NSIS 模板：perMachine、D/C Program Files (x86) 默认目录、固定磁盘下拉选择、简体中文安装器、旧 currentUser 清理与更新模式安装前关闭应用（影响 Windows 安装向导与安装路径；关联 FLOW_ID：`UPDATE_001`）
- `src-tauri/capabilities/default.json` —— 主窗口默认能力、剪贴板写入与官方更新器权限（影响前端可用能力）
- `src-tauri/src/main.rs`、`src-tauri/src/lib.rs` 等 Rust 文件 —— 详见 [代码详细索引：src](src/INDEX.md)

## 资源与生成目录

- `src-tauri/icons/` —— Windows/macOS/Android/iOS 图标与位图资源（影响安装包、窗口和托盘图标；按资源目录整体管理）
- `src-tauri/gen/` —— Tauri 自动生成的 schema，不纳入手写索引且不人工修改
- `src-tauri/target*/` —— Cargo/Tauri 构建缓存，忽略
