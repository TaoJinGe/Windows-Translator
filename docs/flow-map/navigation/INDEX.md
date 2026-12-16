# 功能详细索引：导航

覆盖范围：应用内翻译/历史/设置主视图切换。上级：[功能地图总索引](../INDEX.md)。

### NAV_001 切换主导航视图

FLOW_ID：NAV_001
功能名称：在翻译、历史、设置三个主视图之间切换
入口：顶部导航按钮；托盘「设置」入口也会触发设置视图切换
触发点：点击 `AppNav` 的翻译/历史/设置按钮；收到后端 `open-settings` 事件
客户端文件：`src/frontend/components/App.svelte`、`AppNav.svelte`、`ActiveViewPanel.svelte`、`stores/appState.ts`、`AppOpenSettingsListener.svelte`、`services/openSettingsEventApi.ts`
客户端函数或事件：`AppNav` 点击 → `activeView.set`；`open-settings` 监听 → `activeView.set("settings")`
API/服务端入口：不适用（托盘事件来源见 `WINDOW_004`）
服务端核心文件：不适用
数据影响：只修改前端 `activeView` 状态，不写设置或历史
状态变化：对应页面组件被挂载/销毁；未保存的翻译输入、译文、错误或设置表单在离开页面后丢失；进入历史页不自动读取历史
关联功能：`WINDOW_004`（托盘触发设置页）、`HISTORY_001`（需手动刷新）
风险等级：低（无确认丢失提示；页面状态不保留）
验证方式：逐一点击三个标签，预期内容与高亮切换；在翻译页输入文本后切到设置再切回，预期输入已清空；从托盘点「设置」预期直接进入设置页
状态：已实现
