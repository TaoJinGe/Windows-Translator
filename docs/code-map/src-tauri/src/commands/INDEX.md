# 代码详细索引：src-tauri/src/commands

覆盖范围：`src-tauri/src/commands/` 下全部 14 个文件。上级：[代码详细索引：src-tauri/src](../INDEX.md)。

## 注册与设置

- `src-tauri/src/commands/mod.rs` —— 声明命令模块并注册 13 个 Tauri command：`translate_text`、`get_settings`、`save_settings`、`get_history`、`clear_history`、`copy_to_clipboard`、`show_main_window`、`hide_main_window`、`toggle_main_window`、`update_global_hotkey`、`get_app_version`、`check_for_updates`、`open_release_page`（影响前端可调用 API）
- `src-tauri/src/commands/settings.rs` —— `get_settings` / `save_settings`：保存前同步快捷键和自启动，写入设置后应用置顶（关联 FLOW_ID：`SETTINGS_001`、`SETTINGS_002`）
- `src-tauri/src/commands/settings_hotkey.rs` —— 设置中的全局快捷键变化时替换系统快捷键（关联 FLOW_ID：`SETTINGS_002`、`WINDOW_002`）
- `src-tauri/src/commands/settings_autostart.rs` —— 设置中的开机自启动变化时同步系统设置（关联 FLOW_ID：`SETTINGS_002`）
- `src-tauri/src/commands/settings_window.rs` —— 将 `alwaysOnTop` 应用到主窗口（关联 FLOW_ID：`SETTINGS_002`、`WINDOW_007`）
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

## 更新检查

- `src-tauri/src/commands/update.rs` —— 暴露 `get_app_version`、`check_for_updates`、`open_release_page`；打开页面前校验 URL 白名单，再交给 opener 插件（关联 FLOW_ID：`UPDATE_001`）
