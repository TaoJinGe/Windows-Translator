# 代码详细索引：src-tauri/src

覆盖范围：`src-tauri/src/` 顶层 Rust 文件及 7 个功能子目录。上级：[代码详细索引：src-tauri](../INDEX.md)。

## 启动与组装

- `src-tauri/src/main.rs` —— Windows 发布构建隐藏控制台的二进制入口，调用库 `run()`（影响程序启动）
- `src-tauri/src/lib.rs` —— 声明后端模块并暴露 `run()`，转发到应用运行入口（影响后端模块组织）
- `src-tauri/src/app_run.rs` —— 组装 Tauri Builder：注册 HTTP 客户端、更新安装暂存状态、插件、setup、窗口事件和命令处理器，并在退出事件补存窗口位置/尺寸（影响启动、事件与 API 注册；关联 FLOW_ID：`STARTUP_001`、`UPDATE_001`、`WINDOW_008`）
- `src-tauri/src/app_state.rs` —— 通过 `manage` 注入共享 `reqwest::Client`（影响翻译网络请求；关联 FLOW_ID：`TRANSLATE_001`）
- `src-tauri/src/app_setup.rs` —— setup 主流程：安装自启动插件、读设置、应用窗口偏好、按 `launchAtStartup` 同步自启动、创建托盘、注册全局快捷键（关联 FLOW_ID：`STARTUP_001`）
- `src-tauri/src/app_setup_settings.rs` —— 启动读取设置，失败时回退默认设置（关联 FLOW_ID：`STARTUP_001`）
- `src-tauri/src/app_setup_window.rs` —— 启动时应用置顶、窗口尺寸和位置偏好（关联 FLOW_ID：`STARTUP_001`、`WINDOW_007`、`WINDOW_008`）
- `src-tauri/src/app_setup_autostart.rs` —— 启动时按 `launchAtStartup` 同步开机自启动，静默启动不强制注册（关联 FLOW_ID：`STARTUP_001`）
- `src-tauri/src/app_setup_autostart_plugin.rs` —— 安装 `tauri-plugin-autostart`，给开机启动注册命令附加 `--autostart` 参数（影响开机自启动来源识别）
- `src-tauri/src/app_setup_tray.rs` —— 启动时创建系统托盘（关联 FLOW_ID：`STARTUP_001`、`WINDOW_003`）
- `src-tauri/src/app_setup_hotkey.rs` —— 启动时注册全局快捷键（关联 FLOW_ID：`STARTUP_001`、`WINDOW_002`）
- `src-tauri/src/app_clipboard_plugin.rs` —— 安装剪贴板管理器插件（关联 FLOW_ID：`TRANSLATE_003`、`HISTORY_003`）
- `src-tauri/src/app_global_shortcut_plugin.rs` —— 安装全局快捷键插件（关联 FLOW_ID：`WINDOW_002`）
- `src-tauri/src/app_updater_plugin.rs` —— 安装官方 Tauri Updater 插件，提供更新检查与 Update 下载/签名校验能力（关联 FLOW_ID：`UPDATE_001`）
- `src-tauri/src/autostart.rs` —— 桌面平台启用/禁用开机自启动，非桌面平台返回空操作（关联 FLOW_ID：`STARTUP_001`、`SETTINGS_002`）
- `src-tauri/src/startup.rs` —— 识别 `--autostart` 启动来源，计算静默启动/手动直接显示的主窗口可见性，并读取独立的开机自启状态（关联 FLOW_ID：`STARTUP_001`、`SETTINGS_001`、`SETTINGS_002`）
- `src-tauri/src/update_installer.rs` —— 管理更新安装程序的临时暂存、下载进度事件、清理及 `ShellExecuteW` 启动（关联 FLOW_ID：`UPDATE_001`）

## 窗口事件

- `src-tauri/src/app_window_event.rs` —— 将窗口事件转发给关闭、失焦和尺寸变化处理器（关联 FLOW_ID：`WINDOW_005`、`WINDOW_007`、`WINDOW_008`）
- `src-tauri/src/app_window_close_event.rs` —— 拦截关闭请求，阻止真正关闭并交给窗口控制（关联 FLOW_ID：`WINDOW_005`）
- `src-tauri/src/app_window_focus_event.rs` —— 主窗口失焦时取消置顶（关联 FLOW_ID：`WINDOW_007`）

## 功能子目录

- `src-tauri/src/api/` —— OpenAI 兼容请求构造、HTTP/SSE 翻译、流事件与思考内容过滤（影响翻译链路；详见 [代码详细索引](api/INDEX.md)）
- `src-tauri/src/commands/` —— 暴露给前端的 Tauri 命令、启动可见性查询、更新暂存/启动与设置/翻译副作用模块（影响前后端边界；详见 [代码详细索引](commands/INDEX.md)）
- `src-tauri/src/config/` —— 设置结构、默认值、迁移归一化与语言对校验（影响设置读写；详见 [代码详细索引](config/INDEX.md)）
- `src-tauri/src/hotkey/` —— 全局快捷键注册、更新、回滚与按键解析（影响窗口切换入口；详见 [代码详细索引](hotkey/INDEX.md)）
- `src-tauri/src/storage/` —— 设置与历史的 JSON 路径、读写和窗口位置/尺寸写入（影响本地持久化；详见 [代码详细索引](storage/INDEX.md)）
- `src-tauri/src/tray/` —— 托盘创建、菜单/图标事件、显示/设置/退出动作（影响托盘交互；详见 [代码详细索引](tray/INDEX.md)）
- `src-tauri/src/window/` —— 主窗口显示/隐藏/切换、关闭处理和窗口位置/尺寸记忆（影响窗口行为；详见 [代码详细索引](window/INDEX.md)）
