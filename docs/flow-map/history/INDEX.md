# 功能详细索引：历史记录

覆盖范围：历史页的手动读取、清空和文本复制。历史写入发生在 `TRANSLATE_001`，本域只覆盖用户可见的历史管理。上级：[功能地图总索引](../INDEX.md)。

### HISTORY_001 读取历史记录

FLOW_ID：HISTORY_001
功能名称：手动刷新历史列表
入口：历史页「刷新」按钮
触发点：点击 `HistoryRefreshButton`
客户端文件：`src/frontend/components/HistoryPanel.svelte`、`HistoryRefreshButton.svelte`、`HistoryItem.svelte`、`stores/loadHistory.ts`、`historyStore.ts`、`services/getHistoryApi.ts`
客户端函数或事件：`HistoryRefreshButton.refresh` → `loadHistory` → `get_history`
API/服务端入口：Tauri command `get_history`
服务端核心文件：`src-tauri/src/commands/history.rs`、`storage/history_store.rs`
数据影响：读取 `history.json`；不写文件
状态变化：成功时用后端数组替换 `historyStore`；空文件返回空数组。当前不在启动、进入历史页或翻译完成时自动调用；失败没有前端 catch/提示
关联功能：`TRANSLATE_001`（历史记录写入）、`HISTORY_002`
风险等级：低到中（需手动刷新；后端异步写入与刷新存在时序竞争；失败无 UI 反馈）
验证方式：完成一次翻译后进入历史页，点击刷新，预期出现新记录且新记录在顶部；无 `history.json` 时预期显示「暂无历史记录」；后端读取失败时观察控制台/界面表现
状态：已实现

### HISTORY_002 清空历史记录

FLOW_ID：HISTORY_002
功能名称：清空全部历史记录
入口：历史页「清空历史」按钮
触发点：点击 `ClearHistoryButton`
客户端文件：`src/frontend/components/HistoryPanel.svelte`、`ClearHistoryButton.svelte`、`stores/removeHistory.ts`、`historyStore.ts`、`services/clearHistoryApi.ts`
客户端函数或事件：`ClearHistoryButton` 点击 → `removeHistory` → `clear_history`
API/服务端入口：Tauri command `clear_history`
服务端核心文件：`src-tauri/src/commands/history.rs`、`storage/history_store.rs`
数据影响：将 `history.json` 写为空数组；不修改设置
状态变化：成功后 `historyStore` 置空，历史页显示空状态；无确认弹窗、无失败提示
关联功能：`HISTORY_001`、`TRANSLATE_001`
风险等级：低（误操作无确认；后端失败时无 UI 提示，store 可能不更新）
验证方式：存在历史记录时点击清空，预期列表变空且重启后仍为空；在无写权限或命令失败场景观察是否出现未处理拒绝
状态：已实现

### HISTORY_003 复制历史原文或译文

FLOW_ID：HISTORY_003
功能名称：将一条历史记录的原文或译文写入剪贴板
入口：历史页每条记录下方的「复制原文」「复制译文」按钮
触发点：点击对应的 `CopyHistoryTextButton`
客户端文件：`src/frontend/components/HistoryItem.svelte`、`CopyHistoryTextButton.svelte`、`services/clipboard.ts`、`clipboardApi.ts`
客户端函数或事件：`copyHistoryText` → `copyText`；Tauri 环境调用 `copy_to_clipboard`，非 Tauri 环境调用浏览器剪贴板
API/服务端入口：Tauri command `copy_to_clipboard`（参数 `text`）
服务端核心文件：`src-tauri/src/commands/clipboard.rs`、`app_clipboard_plugin.rs`
数据影响：只写系统剪贴板，不修改历史
状态变化：`copied` 本地状态为真，按钮文案切换 1.2 秒后恢复；复制失败没有本地 catch；空文本仍会切换文案（底层 `copyText` 会直接返回）
关联功能：`TRANSLATE_003`（共用剪贴板入口）、`HISTORY_001`
风险等级：低（空文本反馈不准确；失败无 UI 提示）
验证方式：刷新出一条历史记录后点击复制原文/译文并粘贴，预期与被选文本一致；1.2 秒后预期按钮文案恢复；对空译文点击复制，观察按钮是否仍显示已复制
状态：已实现
