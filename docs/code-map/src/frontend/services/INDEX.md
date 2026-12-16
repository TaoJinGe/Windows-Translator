# 代码详细索引：src/frontend/services

覆盖范围：`src/frontend/services/` 下全部 23 个服务文件。上级：[代码详细索引：src/frontend](../INDEX.md)。

## 启动、设置与窗口 API

- `src/frontend/services/getSettingsApi.ts` —— 读取设置；Tauri 运行时调用 `get_settings`，浏览器预览返回默认设置（关联 FLOW_ID：`SETTINGS_001`）
- `src/frontend/services/saveSettingsApi.ts` —— 保存设置；Tauri 运行时调用 `save_settings`，否则原样返回（关联 FLOW_ID：`SETTINGS_002`）
- `src/frontend/services/getHistoryApi.ts` —— 读取历史；Tauri 运行时调用 `get_history`，否则返回空列表（关联 FLOW_ID：`HISTORY_001`）
- `src/frontend/services/clearHistoryApi.ts` —— 清空历史；Tauri 运行时调用 `clear_history`，否则无操作（关联 FLOW_ID：`HISTORY_002`）
- `src/frontend/services/openSettingsEventApi.ts` —— 监听 `open-settings` 事件，返回取消监听函数；非 Tauri 环境为空实现（关联 FLOW_ID：`WINDOW_004`）
- `src/frontend/services/showMainWindowApi.ts` —— Tauri 运行时调用 `show_main_window`（关联 FLOW_ID：`SETTINGS_001`、`WINDOW_001`）
- `src/frontend/services/hideMainWindowApi.ts` —— Tauri 运行时调用 `hide_main_window`（关联 FLOW_ID：`WINDOW_001`）
- `src/frontend/services/tauriRuntime.ts` —— 通过 `__TAURI_INTERNALS__` 判断是否处于 Tauri 运行时，供各 API 与服务分支（影响所有桌面能力降级）

## 翻译流程

- `src/frontend/services/translator.ts` —— 翻译总编排：读取设置、校验 API Key、按需监听流式事件、调用 `translate_text` 并清理监听（关联 FLOW_ID：`TRANSLATE_001`）
- `src/frontend/services/translationApi.ts` —— 调用 Tauri 命令 `translate_text`（关联 FLOW_ID：`TRANSLATE_001`）
- `src/frontend/services/translationStreamApi.ts` —— Tauri 环境下监听 `translation-stream` 事件（关联 FLOW_ID：`TRANSLATE_001`）
- `src/frontend/services/translationRequestId.ts` —— 生成翻译请求 ID，优先 `crypto.randomUUID`，否则时间戳加随机数（关联 FLOW_ID：`TRANSLATE_001`）
- `src/frontend/services/translationRunner.ts` —— 累积流式增量并回调界面，返回最终译文（关联 FLOW_ID：`TRANSLATE_001`）
- `src/frontend/services/translationApiKey.ts` —— 翻译前检查 `apiKey` 非空，缺失时抛出中文错误（关联 FLOW_ID：`TRANSLATE_001`）

## 语言、模型与快捷键

- `src/frontend/services/languageSettings.ts` —— 合并新的源/目标语言后保存整份设置（关联 FLOW_ID：`TRANSLATE_002`）
- `src/frontend/services/applyProviderDefaults.ts` —— 选择模型公司后套用其默认 API Base URL 与首个模型，并保留已有值兜底（关联 FLOW_ID：`SETTINGS_002`）
- `src/frontend/services/findSelectedProvider.ts` —— 按当前 API Base URL 反查模型公司，未匹配时回退到自定义项（影响设置页服务商显示）
- `src/frontend/services/settingsHotkeyRecorder.ts` —— 将设置页按键录制事件转为快捷键并写入当前表单字段（关联 FLOW_ID：`SETTINGS_002`）

## 剪贴板

- `src/frontend/services/clipboard.ts` —— 复制通用入口：空白文本忽略；Tauri 走原生命令，浏览器走 `navigator.clipboard`（关联 FLOW_ID：`TRANSLATE_003`、`HISTORY_003`）
- `src/frontend/services/clipboardApi.ts` —— 调用 Tauri 命令 `copy_to_clipboard`（关联 FLOW_ID：`TRANSLATE_003`、`HISTORY_003`）

## 更新检查

- `src/frontend/services/getAppVersionApi.ts` —— 桌面环境调用 `get_app_version` 读取当前版本，浏览器预览返回空字符串（关联 FLOW_ID：`UPDATE_001`）
- `src/frontend/services/checkForUpdatesApi.ts` —— 桌面环境调用 `check_for_updates`，浏览器预览抛出仅桌面应用可用的错误（关联 FLOW_ID：`UPDATE_001`）
- `src/frontend/services/openReleasePageApi.ts` —— 桌面环境调用 `open_release_page`，浏览器预览抛出仅桌面应用可用的错误（关联 FLOW_ID：`UPDATE_001`）
