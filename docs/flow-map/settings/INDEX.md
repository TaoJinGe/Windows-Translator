# 功能详细索引：设置

覆盖范围：设置读取、表单编辑、持久化及保存时的系统副作用。上级：[功能地图总索引](../INDEX.md)。

### SETTINGS_001 启动加载设置

FLOW_ID：SETTINGS_001
功能名称：前端启动时读取后端设置并按静默配置决定是否显示主窗口
入口：应用启动生命周期 `AppStartup`
触发点：`AppLifecycle` 挂载后，`AppStartup.onMount` 执行
客户端文件：`src/frontend/components/AppLifecycle.svelte`、`AppStartup.svelte`、`stores/loadSettings.ts`、`settingsStore.ts`、`services/getSettingsApi.ts`、`services/showMainWindowApi.ts`、`services/shouldShowMainWindowOnStartupApi.ts`
客户端函数或事件：`AppStartup.initializeWindow` → `loadSettings` → `getSettings` → `shouldShowMainWindowOnStartup` → 条件调用 `showMainWindow`
API/服务端入口：Tauri commands `get_settings`、`should_show_main_window_on_startup`、`show_main_window`
服务端核心文件：`src-tauri/src/commands/settings.rs`、`commands/startup.rs`、`startup.rs`、`storage/settings_store.rs`、`config/app_settings_normalize.rs`、`config/app_settings_default.rs`、`commands/window.rs`
数据影响：读取 `settings.json`（含 `silentStartup`、`showMainWindowOnManualLaunch`）；文件不存在时返回默认设置；读取成功后写入前端 `settingsStore`
状态变化：设置加载成功或失败后都会查询启动可见性；结果为 `true` 才调用 `showMainWindow`，否则保持主窗口隐藏；加载或查询失败只记录在前端控制台并回退显示主窗口；`normalize` 会改写版本为 4、语言、默认语言对，并把 `alwaysOnTop` 置为 `false`；`launchAtStartup` 与 `silentStartup` 互不强制改写
关联功能：`STARTUP_001`（后端启动初始化）、`WINDOW_001`（显示主窗口）
风险等级：中（设置读取失败被吞掉但窗口继续显示；浏览器预览只使用默认设置；`alwaysOnTop` 归一化会丢失已保存的置顶值）
验证方式：正常启动后检查设置页显示上次保存的值；删除/破坏 `settings.json` 后重启，预期使用默认设置且主窗口仍出现；开启静默启动且未勾选手动直接显示后重启，预期只驻留托盘；再勾选手动直接显示后，普通启动显示主窗口而带 `--autostart` 的启动仍隐藏；旧设置缺少新字段时两项均默认关闭且主窗口出现；保存置顶后重启，预期当前实现会不再置顶（待确认是否符合预期）
状态：已实现

### SETTINGS_002 编辑并保存设置

FLOW_ID：SETTINGS_002
功能名称：保存模型、默认语言对、快捷键和窗口/运行偏好，并同步系统状态
入口：设置页；翻译语言选择也会复用同一保存命令
触发点：设置表单提交（「保存设置」按钮或输入框回车）；翻译页语言选择/交换（见 `TRANSLATE_002`）
客户端文件：`src/frontend/components/SettingsPanel.svelte`、`ProviderSettings.svelte`、`TranslationSettings.svelte`、`HotkeySettings.svelte`、`HotkeyInput.svelte`、`WindowSettings.svelte`、`SaveSettingsButton.svelte`、`services/applyProviderDefaults.ts`、`findSelectedProvider.ts`、`settingsHotkeyRecorder.ts`、`saveSettingsApi.ts`、`stores/persistSettings.ts`、`settingsStore.ts`
客户端函数或事件：`SettingsPanel.save` → `persistSettings` → `save_settings`；模型公司变更 → `selectProvider`/`applyProviderDefaults`；快捷键输入 → `startRecording`/`recordHotkey`；全局快捷键保存后由后端同步
API/服务端入口：Tauri command `save_settings`（参数 `settings`）；保存链路还可能调用全局快捷键和开机自启动相关后端逻辑
服务端核心文件：`src-tauri/src/commands/settings.rs`、`settings_hotkey.rs`、`settings_autostart.rs`、`settings_window.rs`、`storage/settings_store.rs`、`hotkey/global_hotkey.rs`、`autostart.rs`
数据影响：写入 `settings.json`（API 地址/Key/模型、源/目标语言、默认语言对、三个快捷键、关闭行为、置顶/流式/自启动/静默启动/手动启动直接显示/位置与大小记忆、窗口坐标/宽高和版本）；可能修改系统全局快捷键与开机自启动项
状态变化：保存前按变化同步全局快捷键（失败回滚旧键）和开机自启动（仅比较 `launchAtStartup` 前后值；静默启动不强制注册开机自启）；成功写盘后应用当前窗口置顶；若开启尺寸记忆则立即补存当前主窗口宽高；前端更新 store 并显示「设置已保存」；失败时弹出 alert，store 不更新
关联功能：`WINDOW_002`（全局快捷键更新与切换窗口）、`WINDOW_007`（置顶）、`WINDOW_008`（尺寸记忆）、`STARTUP_001`（下次启动读取这些设置）、`TRANSLATE_002`（复用保存）
风险等级：高（同时涉及本地配置、系统快捷键和自启动；保存顺序为先副作用后写盘；置顶值读取时会被归一化；热键冲突会导致整个保存失败）
验证方式：修改 API 地址/Key/模型、默认语言对、快捷键和窗口选项后保存，预期状态文案出现且 `settings.json` 更新；勾选静默启动后「开机自启动」自动勾选但仍可取消；取消后保存预期 `launchAtStartup = false` 且系统开机启动项禁用，下次启动不会因静默启动仍开启而重新注册；关闭静默启动时也能勾选、取消并保存「手动启动时直接打开主界面」；取消静默启动后手动启动直接显示主窗口；勾选手动直接显示后普通启动显示主窗口而开机启动仍隐藏；勾选「记住上次窗口大小」并保存后，调整窗口大小、关闭或托盘退出，重启确认恢复宽高；使用被占用快捷键保存，预期 alert 显示错误且原快捷键保留；重启后核对各项设置，特别检查置顶是否保留；浏览器预览下确认只更新内存 store
状态：已实现；置顶持久化为当前已知限制
