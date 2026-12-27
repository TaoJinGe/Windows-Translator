# 代码详细索引：src/frontend/components

覆盖范围：`src/frontend/components/` 下全部 29 个 Svelte 组件。上级：[代码详细索引：src/frontend](../INDEX.md)。

## 应用壳与生命周期

- `src/frontend/components/AppLifecycle.svelte` —— 挂载启动、设置打开监听与 Escape 隐藏三个生命周期组件（影响全局启动和窗口快捷行为）
- `src/frontend/components/AppStartup.svelte` —— 启动时加载设置并查询启动可见性，非静默启动按规则显示主窗口（影响启动流程；关联 FLOW_ID：`SETTINGS_001`、`STARTUP_001`、`WINDOW_001`）
- `src/frontend/components/AppOpenSettingsListener.svelte` —— 监听后端 `open-settings` 事件并切换到设置页（影响托盘设置入口；关联 FLOW_ID：`WINDOW_004`）
- `src/frontend/components/AppEscapeHideShortcut.svelte` —— 监听页面 Escape 键并隐藏主窗口（影响窗口快捷隐藏；关联 FLOW_ID：`WINDOW_001`）
- `src/frontend/components/AppNav.svelte` —— 主导航按钮，切换翻译/历史/设置视图（影响页面导航；关联 FLOW_ID：`NAV_001`）
- `src/frontend/components/ActiveViewPanel.svelte` —— 按 `activeView` 渲染对应页面容器（影响页面切换；关联 FLOW_ID：`NAV_001`）

## 翻译页

- `src/frontend/components/TranslatePanel.svelte` —— 翻译页容器（`translate-panel`），持有输入/结果/加载/错误状态并编排翻译、清空、复制、语言切换与页面快捷键；原文与结果文本域共享剩余空间（影响核心翻译交互；关联 FLOW_ID：`TRANSLATE_001`、`TRANSLATE_002`、`TRANSLATE_003`、`TRANSLATE_004`）
- `src/frontend/components/LanguageSelector.svelte` —— 源/目标语言下拉框与交换按钮，向上派发 `change`/`swap`（影响翻译语言栏；关联 FLOW_ID：`TRANSLATE_002`）
- `src/frontend/components/TranslationInput.svelte` —— 原文输入框，绑定文本并转发键盘事件（影响原文输入）
- `src/frontend/components/TranslationResultBox.svelte` —— 只读译文显示框（影响译文展示）
- `src/frontend/components/TranslateActionBar.svelte` —— 翻译/复制/清空按钮的布局容器（影响翻译操作区）
- `src/frontend/components/TranslateButton.svelte` —— 翻译按钮，请求进行中禁用（影响翻译操作触发）
- `src/frontend/components/CopyResultButton.svelte` —— 复制译文按钮，仅转发点击事件（关联 FLOW_ID：`TRANSLATE_003`）
- `src/frontend/components/ClearButton.svelte` —— 清空按钮，仅转发点击事件（关联 FLOW_ID：`TRANSLATE_004`）

## 设置页

- `src/frontend/components/SettingsPanel.svelte` —— 设置表单容器，读取 store、处理模型服务商选择/快捷键录制、提交保存并挂载更新区域（影响设置流程；关联 FLOW_ID：`SETTINGS_002`、`UPDATE_001`）
- `src/frontend/components/ProviderSettings.svelte` —— 模型公司、模型名、API Base URL、API Key 与自定义模型输入（影响模型配置 UI）
- `src/frontend/components/TranslationSettings.svelte` —— 默认互译语言下拉框（影响默认语言对配置）
- `src/frontend/components/HotkeySettings.svelte` —— 组合三个快捷键输入项（影响快捷键配置 UI）
- `src/frontend/components/HotkeyInput.svelte` —— 只读快捷键录入框，聚焦/点击开始录制、按键完成录制（影响快捷键录制交互）
- `src/frontend/components/WindowSettings.svelte` —— 关闭行为、窗口置顶、流式输出、开机自启动、静默启动、独立的手动启动直接显示设置、窗口位置与大小记忆选项（影响窗口与启动偏好；关联 FLOW_ID：`SETTINGS_002`、`WINDOW_008`）
- `src/frontend/components/SaveSettingsButton.svelte` —— 提交按钮与保存状态提示（影响设置提交）
- `src/frontend/components/UpdateSettings.svelte` —— 更新区：显示当前版本、检查更新、显示下载进度、暂存安装程序、打开 NSIS 安装向导并处理重新打开/清理（影响软件更新交互；关联 FLOW_ID：`UPDATE_001`）

## 历史页

- `src/frontend/components/HistoryPanel.svelte` —— 历史页容器，显示刷新/清空操作、空状态和记录列表（影响历史页展示；关联 FLOW_ID：`HISTORY_001`、`HISTORY_002`、`HISTORY_003`）
- `src/frontend/components/HistoryRefreshButton.svelte` —— 触发重新读取历史（关联 FLOW_ID：`HISTORY_001`）
- `src/frontend/components/ClearHistoryButton.svelte` —— 触发清空历史（关联 FLOW_ID：`HISTORY_002`）
- `src/frontend/components/HistoryItem.svelte` —— 单条历史展示（时间、语言、原文、译文）及原文/译文复制按钮（关联 FLOW_ID：`HISTORY_001`、`HISTORY_003`）
- `src/frontend/components/CopyHistoryTextButton.svelte` —— 复制指定文本并短暂显示已复制状态（关联 FLOW_ID：`HISTORY_003`）

## 未接入的预留组件

- `src/frontend/components/WindowHeader.svelte` —— 预留窗口头部组件，当前未被 `App.svelte` 挂载
- `src/frontend/components/IconButton.svelte` —— 通用图标按钮，仅被未接入的 `WindowHeader.svelte` 使用
