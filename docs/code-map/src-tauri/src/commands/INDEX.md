# 代码详细索引：src-tauri/src/commands

覆盖范围：`src-tauri/src/commands/` 下全部 15 个文件。上级：[代码详细索引：src-tauri/src](../INDEX.md)。

## 注册与设置

- `src-tauri/src/commands/mod.rs` —— 声明命令模块并注册 14 个 Tauri command：`translate_text`、`get_settings`、`save_settings`、`should_show_main_window_on_startup`、`prepare_update_installer`、`launch_update_installer`、`discard_update_installer`、`get_history`、`clear_history`、`copy_to_clipboard`、`show_main_window`、`hide_main_window`、`toggle_main_window`、`update_global_hotkey`（影响前端可调用 API）
- `src-tauri/src/commands/settings.rs` —— `get_settings` / `save_settings`：保存前按 `launchAtStartup` 同步开机自启动和快捷键，写入设置后应用置顶，并在开启尺寸记忆时补存当前窗口尺寸（关联 FLOW_ID：`SETTINGS_001`、`SETTINGS_002`、`WINDOW_008`）
- `src-tauri/src/commands/settings_hotkey.rs` —— 设置中的全局快捷键变化时替换系统快捷键（关联 FLOW_ID：`SETTINGS_002`、`WINDOW_002`）
- `src-tauri/src/commands/settings_autostart.rs` —— 设置中的开机自启动有效状态变化时同步系统设置（关联 FLOW_ID：`SETTINGS_002`）
- `src-tauri/src/commands/settings_window.rs` —— 将 `alwaysOnTop` 应用到主窗口（关联 FLOW_ID：`SETTINGS_002`、`WINDOW_007`）
- `src-tauri/src/commands/startup.rs` —— `should_show_main_window_on_startup` command：读取设置与启动来源，只读返回启动时是否自动显示主窗口（关联 FLOW_ID：`STARTUP_001`、`SETTINGS_001`）
- `src-tauri/src/commands/update_installer.rs` —— 注册更新安装命令：`prepare_update_installer` 下载校验并暂存，`launch_update_installer` 启动 NSIS，`discard_update_installer` 清理暂存（关联 FLOW_ID：`UPDATE_001`）
- `src-tauri/src/commands/hotkey.rs` —— 暴露 `update_global_hotkey` command 以便更新系统快捷键；当前前端没有对应调用入口（关联 FLOW_ID：`WINDOW_002`）

## 翻译与历史

- `src-tauri/src/commands/translate.rs` —— `translate_text` 命令：读取磁盘设置、校验 API Key、按 `streamOutput` 选择流式/非流式请求，成功后异步追加历史并返回译文（关联 FLOW_ID：`TRANSLATE_001`）
- `src-tauri/src/commands/translation_api_key.rs` —— 校验 API Key 非空，缺失时返回中文错误（关联 FLOW_ID：`TRANSLATE_001`）
- `src-tauri/src/commands/translation_history_item.rs` —— 用请求、译文、模型、UUID 和 UTC RFC3339 时间构造历史条目（关联 FLOW_ID：`TRANSLATE_001`、`HISTORY_001`）
- `src-tauri/src/commands/translation_history_append.rs` —— 构造历史条目并在阻塞线程池中追加，失败被忽略（关联 FLOW_ID：`TRANSLATE_001`）
- `src-tauri/src/commands/history.rs` —— 定义 camelCase 历史条目结构，暴露 `get_history` / `clear_history`（关联 FLOW_ID：`HISTORY_001`、`HISTORY_002`）

## 窗口与剪贴板

- `src-tauri/src/commands/clipboard.rs` —— `copy_to_clipboard` 命令，通过剪贴板插件写入文本（关联 FLOW_ID：`TRANSLATE_003`、`HISTORY_003`）
- `src-tauri/src/commands/window.rs` —— 暴露 `show_main_window`、`hide_main_window`、`toggle_main_window` 三个窗口命令（关联 FLOW_ID：`WINDOW_001`）
