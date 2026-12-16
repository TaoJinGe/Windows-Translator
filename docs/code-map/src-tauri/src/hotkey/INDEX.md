# 代码详细索引：src-tauri/src/hotkey

覆盖范围：`src-tauri/src/hotkey/` 下全部 2 个 Rust 文件。上级：[代码详细索引：src-tauri/src](../INDEX.md)。

- `src-tauri/src/hotkey/mod.rs` —— 导出全局快捷键模块（影响模块组织）
- `src-tauri/src/hotkey/global_hotkey.rs` —— 解析并规范化快捷键字符串，注册按下时切换主窗口的回调；提供全量注销后的更新与失败回滚；错误映射为中文提示（关联 FLOW_ID：`WINDOW_002`、`SETTINGS_002`）
