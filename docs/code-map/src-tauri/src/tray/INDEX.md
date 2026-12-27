# 代码详细索引：src-tauri/src/tray

覆盖范围：`src-tauri/src/tray/` 下全部 8 个 Rust 文件。上级：[代码详细索引：src-tauri/src](../INDEX.md)。

- `src-tauri/src/tray/mod.rs` —— 导出托盘相关模块（影响模块组织）
- `src-tauri/src/tray/app_tray.rs` —— 创建托盘图标，挂载菜单、菜单事件和图标事件，关闭左键直接弹菜单（关联 FLOW_ID：`WINDOW_003`、`WINDOW_004`、`WINDOW_006`）
- `src-tauri/src/tray/tray_menu.rs` —— 创建「显示/隐藏」「设置」「退出」菜单项（影响托盘菜单）
- `src-tauri/src/tray/tray_menu_event.rs` —— 按菜单 ID 分发到显示/隐藏、设置或退出动作（影响托盘菜单行为）
- `src-tauri/src/tray/tray_icon_event.rs` —— 鼠标左键抬起时始终显示主窗口并置前（不切换隐藏；关联 FLOW_ID：`WINDOW_003`）
- `src-tauri/src/tray/tray_show_action.rs` —— 提供切换显示/隐藏和显示并置前两个窗口动作（关联 FLOW_ID：`WINDOW_003`）
- `src-tauri/src/tray/tray_settings_action.rs` —— 显示主窗口并发出 `open-settings` 事件（关联 FLOW_ID：`WINDOW_004`）
- `src-tauri/src/tray/tray_quit_action.rs` —— 先按设置保存窗口位置和尺寸，再退出应用（关联 FLOW_ID：`WINDOW_006`、`WINDOW_008`）
