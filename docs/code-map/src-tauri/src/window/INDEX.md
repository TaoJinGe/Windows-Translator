# 代码详细索引：src-tauri/src/window

覆盖范围：`src-tauri/src/window/` 下全部 3 个 Rust 文件。上级：[代码详细索引：src-tauri/src](../INDEX.md)。

- `src-tauri/src/window/mod.rs` —— 导出窗口控制和位置记忆模块（影响模块组织）
- `src-tauri/src/window/window_control.rs` —— 先恢复最小化再显示并聚焦主窗口、隐藏窗口、可见且聚焦时隐藏否则显示；关闭请求时保存位置并按设置隐藏到托盘或最小化（关联 FLOW_ID：`WINDOW_001`、`WINDOW_003`、`WINDOW_005`）
- `src-tauri/src/window/window_position_memory.rs` —— 按设置恢复保存的物理坐标；关闭或退出时读取并更新设置中的窗口位置（关联 FLOW_ID：`WINDOW_005`、`WINDOW_006`）
