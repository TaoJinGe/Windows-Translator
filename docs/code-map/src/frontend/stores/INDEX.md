# 代码详细索引：src/frontend/stores

覆盖范围：`src/frontend/stores/` 下全部 7 个 store/动作文件。上级：[代码详细索引：src/frontend](../INDEX.md)。

- `src/frontend/stores/settingsStore.ts` —— 全局设置 store，初始为前端默认设置（影响设置、翻译和快捷键读取）
- `src/frontend/stores/loadSettings.ts` —— 调用设置读取 API 并写入 `settingsStore`（关联 FLOW_ID：`SETTINGS_001`）
- `src/frontend/stores/persistSettings.ts` —— 调用设置保存 API，成功后用返回值更新 `settingsStore`（关联 FLOW_ID：`SETTINGS_002`）
- `src/frontend/stores/historyStore.ts` —— 历史记录列表 store，初始为空（影响历史页数据展示）
- `src/frontend/stores/loadHistory.ts` —— 调用历史读取 API 并写入 `historyStore`（关联 FLOW_ID：`HISTORY_001`）
- `src/frontend/stores/removeHistory.ts` —— 调用历史清空 API，成功后把本地 store 置空（关联 FLOW_ID：`HISTORY_002`）
- `src/frontend/stores/appState.ts` —— 当前主视图 store，类型为翻译/设置/历史，默认翻译（关联 FLOW_ID：`NAV_001`）
