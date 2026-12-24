# 功能详细索引：翻译与语言

覆盖范围：翻译页中的翻译请求、语言对切换/交换、复制和清空。上级：[功能地图总索引](../INDEX.md)。

布局约定：翻译页随主窗口尺寸变化；应用外壳填满窗口并固定 14px 内边距，两个文本域共享剩余高度并填满宽度，文本域自身不可拖拽缩放（不新增 FLOW_ID）。

### TRANSLATE_001 发起翻译并显示结果

FLOW_ID：TRANSLATE_001
功能名称：发起翻译并按配置显示译文（含可选流式输出）
入口：翻译页；`src/frontend/components/TranslatePanel.svelte` 的翻译按钮和原文输入框
触发点：点击「翻译」；原文输入框聚焦时按下 `translateHotkey`（默认 `Ctrl+Enter`）；文本为空或正在加载时直接返回
客户端文件：`src/frontend/components/TranslatePanel.svelte`、`TranslateActionBar.svelte`、`TranslationInput.svelte`、`TranslationResultBox.svelte`、`services/translationRunner.ts`、`translator.ts`、`translationApi.ts`、`translationStreamApi.ts`、`translationRequestId.ts`、`translationApiKey.ts`
客户端函数或事件：`TranslatePanel.translate` → `runTranslation` → `requestTranslation`；流事件 `translation-stream`；命令 `translate_text`
API/服务端入口：Tauri command `translate_text`（参数 `request`）
服务端核心文件：`src-tauri/src/commands/translate.rs`、`src-tauri/src/api/openai_request.rs`、`openai_client.rs`、`openai_types.rs`、`prompt.rs`、`sse_parser.rs`、`stream_event.rs`、`thinking_filter.rs`、`commands/translation_history_append.rs`、`commands/translation_history_item.rs`
数据影响：读取后端 `settings.json` 中的 API 地址/Key/模型/语言对/`streamOutput`；成功后向 `history.json` 异步追加一条记录（最多 50 条）
状态变化：`loading` 置真、清空旧错误和译文；流式时增量累计到 `translatedText`，最终以 `translate_text` 返回值为准；失败写入 `errorMessage`；`loading` 在 finally 复位
关联功能：`SETTINGS_001`（配置来源）、`HISTORY_001`（新记录需手动刷新后可见）
风险等级：中（网络/模型错误；前端流监听与后端流式开关可能短暂不一致；流式增量在最终过滤前展示；清空不取消进行中请求）
验证方式：保存可用 API 配置后输入非空文本并点击翻译，预期结果框出现译文且历史文件新增记录；开启流式输出后预期出现增量并在完成后显示去除思考内容的最终译文；删除 API Key 后预期出现「请先填写 API Key」；断网后预期出现中文网络错误
状态：已实现

### TRANSLATE_002 切换或交换翻译语言并保存

FLOW_ID：TRANSLATE_002
功能名称：变更当前翻译的源/目标语言并立即持久化
入口：翻译页语言选择栏
触发点：改变源语言/目标语言下拉框；点击 `⇄` 交换按钮（源语言为 `auto` 时交换不执行）
客户端文件：`src/frontend/components/TranslatePanel.svelte`、`LanguageSelector.svelte`、`services/languageSettings.ts`、`stores/persistSettings.ts`
客户端函数或事件：`LanguageSelector` 的 `change`/`swap` 事件 → `TranslatePanel.updateLanguage` / `swapLanguages` → `saveTranslationLanguages` → `save_settings`
API/服务端入口：Tauri command `save_settings`
服务端核心文件：`src-tauri/src/commands/settings.rs`、`settings_hotkey.rs`、`settings_autostart.rs`、`settings_window.rs`、`storage/settings_store.rs`
数据影响：写入 `settings.json` 的 `sourceLang`、`targetLang`（保存整份设置）
状态变化：`settingsStore` 更新；`TranslatePanel.savingLanguage` 防重入；失败时写 `errorMessage`；默认互译语言 `defaultLanguagePair` 不会被同步修改
关联功能：`SETTINGS_002`（共用保存链路）、`TRANSLATE_001`（后续翻译使用新语言）
风险等级：低到中（每次选择即写盘；失败展示在翻译页；与设置页的默认语言对是两套数据）
验证方式：切换源/目标语言后重启应用，预期翻译页保持新选择；源语言选「自动检测」后点击交换，预期语言不变；断开后端写入或使用只读配置后，预期出现错误提示
状态：已实现

### TRANSLATE_003 复制译文

FLOW_ID：TRANSLATE_003
功能名称：把当前译文写入系统剪贴板
入口：翻译页操作栏的「复制」按钮
触发点：点击 `CopyResultButton`
客户端文件：`src/frontend/components/TranslatePanel.svelte`、`TranslateActionBar.svelte`、`CopyResultButton.svelte`、`services/clipboard.ts`、`clipboardApi.ts`
客户端函数或事件：`TranslatePanel.copyResult` → `copyText`；Tauri 环境调用 `copy_to_clipboard`，非 Tauri 环境调用浏览器剪贴板
API/服务端入口：Tauri command `copy_to_clipboard`（参数 `text`）
服务端核心文件：`src-tauri/src/commands/clipboard.rs`、`app_clipboard_plugin.rs`、`capabilities/default.json`
数据影响：只写系统剪贴板，不写设置或历史；空译文直接忽略
状态变化：无成功提示状态；失败经 `normalizeError` 写入 `TranslatePanel.errorMessage`
关联功能：`HISTORY_003`（共用剪贴板入口）
风险等级：低（无成功反馈；浏览器预览需要剪贴板权限或安全上下文）
验证方式：翻译后点击复制并粘贴，预期内容与结果框一致；清空结果后点击复制，预期不覆盖剪贴板；拒绝剪贴板权限后预期出现错误提示
状态：已实现

### TRANSLATE_004 清空翻译区

FLOW_ID：TRANSLATE_004
功能名称：清空原文、译文和错误信息
入口：翻译页操作栏的「清空」按钮
触发点：点击 `ClearButton`；原文输入框聚焦时按下 `clearHotkey`（默认 `Ctrl+Backspace`）
客户端文件：`src/frontend/components/TranslatePanel.svelte`、`TranslateActionBar.svelte`、`ClearButton.svelte`、`utils/hotkey.ts`
客户端函数或事件：`TranslatePanel.clearAll` 或 `handleKeydown`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：不读写设置、历史或后端数据
状态变化：`sourceText`、`translatedText`、`errorMessage` 置空；不重置 `loading`，不取消进行中的翻译
关联功能：`TRANSLATE_001`（进行中请求完成后可能重新写回译文）
风险等级：低（翻译进行中清空后，响应仍可能回填结果）
验证方式：输入文本和译文后点击清空，预期三个显示区域为空；随后重启历史页，预期历史不受影响；翻译进行中点击清空，观察完成后结果是否回填
状态：已实现
