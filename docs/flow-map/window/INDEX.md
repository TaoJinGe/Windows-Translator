# 功能详细索引：启动与窗口系统

覆盖范围：启动初始化与首屏可见性、主窗口显示/隐藏、全局快捷键、托盘、关闭与退出、位置/尺寸与置顶。上级：[功能地图总索引](../INDEX.md)。

### STARTUP_001 应用启动初始化

FLOW_ID：STARTUP_001
功能名称：初始化 Tauri 后端并按启动来源与静默设置显示主窗口
入口：可执行文件启动（开机自启携带 `--autostart`）；前端 `AppLifecycle`/`AppStartup`
触发点：进程启动、Tauri setup 回调、前端根组件挂载
客户端文件：`src/frontend/components/AppLifecycle.svelte`、`AppStartup.svelte`、`stores/loadSettings.ts`、`services/showMainWindowApi.ts`、`services/shouldShowMainWindowOnStartupApi.ts`
客户端函数或事件：`AppStartup.initializeWindow` → `loadSettings` → `shouldShowMainWindowOnStartup` → 条件调用 `showMainWindow`
API/服务端入口：Tauri setup（非 command）；前端调用 `get_settings`、`should_show_main_window_on_startup`、`show_main_window`
服务端核心文件：`src-tauri/src/main.rs`、`lib.rs`、`app_run.rs`、`app_state.rs`、`app_clipboard_plugin.rs`、`app_global_shortcut_plugin.rs`、`app_setup.rs`、`app_setup_settings.rs`、`app_setup_window.rs`、`app_setup_autostart*.rs`、`app_setup_tray.rs`、`app_setup_hotkey.rs`、`startup.rs`、`commands/startup.rs`、`config/*`、`storage/settings_store.rs`
数据影响：读取 `settings.json`（含 `launchAtStartup`、`silentStartup`、`showMainWindowOnManualLaunch`、`rememberWindowSize`、`windowWidth`、`windowHeight`）；仅按 `launchAtStartup` 同步开机自启并在注册命令附加 `--autostart`；启用尺寸记忆时按保存的物理内部宽高恢复窗口；初始化托盘和全局快捷键
状态变化：`tauri.conf.json` 中主窗口初始 `visible:false`；setup 应用窗口偏好（置顶、尺寸、位置）、自启动、托盘、快捷键；前端加载设置后调用启动可见性命令，`true` 时显示并聚焦主窗口，`false` 时保持隐藏并驻留托盘。静默启动关闭时始终显示；静默启动开启时，`--autostart` 启动始终隐藏，手动启动仅在 `showMainWindowOnManualLaunch` 开启时显示；设置读取或查询失败时记录错误并回退显示。自启动与启动快捷键失败被忽略，托盘创建失败会使 setup 返回错误
关联功能：`SETTINGS_001`、`WINDOW_001`、`WINDOW_002`、`WINDOW_007`、`WINDOW_008`
风险等级：高（启动顺序影响窗口显示、托盘常驻和系统集成；部分初始化错误被静默忽略）
验证方式：静默启动关闭时正常启动确认窗口出现、托盘存在、默认热键可切换窗口；开启静默启动且手动直接显示关闭时，普通启动与 `--autostart` 启动都只出现托盘图标；开启手动直接显示后，普通启动显示主窗口而 `--autostart` 启动仍隐藏；启用尺寸记忆并保存后重启确认恢复宽高；检查 `settings.json` 被读取且未丢失，热键仍可唤出窗口
状态：已实现

### WINDOW_001 显示或隐藏主窗口

FLOW_ID：WINDOW_001
功能名称：通过前端命令或 Escape 显示/隐藏主窗口
入口：前端显示命令、Escape 键；后端命令接口
触发点：`AppStartup` 按启动可见性结果条件显示；页面按下 Escape；调用 `show_main_window`、`hide_main_window`、`toggle_main_window`
客户端文件：`src/frontend/components/AppEscapeHideShortcut.svelte`、`AppLifecycle.svelte`、`services/showMainWindowApi.ts`、`hideMainWindowApi.ts`
客户端函数或事件：Escape → `hideMainWindow`；`showMainWindow`；命令返回
API/服务端入口：Tauri commands `show_main_window`、`hide_main_window`、`toggle_main_window`（最后一项当前无前端调用）
服务端核心文件：`src-tauri/src/commands/window.rs`、`window/window_control.rs`
数据影响：不写设置或历史
状态变化：显示时先恢复最小化，再调用 `show` 并聚焦；隐藏时调用 `hide`；切换时窗口可见且聚焦则隐藏，否则显示（显示分支恢复最小化）。Escape 硬编码为全局隐藏，不区分当前页面
关联功能：`STARTUP_001`、`SETTINGS_001`、`WINDOW_005`（关闭按钮也隐藏窗口）
风险等级：中（Escape 弹窗/录制输入时可能受事件冒泡影响；浏览器预览中显示/隐藏命令无效）
验证方式：从托盘或全局热键唤出窗口后按 Escape，预期窗口隐藏且进程仍驻留托盘；连续切换命令，预期可见性切换且聚焦正常；在设置页按 Escape，预期同样隐藏
状态：已实现

### WINDOW_002 全局快捷键切换窗口

FLOW_ID：WINDOW_002
功能名称：注册/更新全局快捷键，并在按下时切换主窗口显示
入口：设置页全局快捷键字段；应用启动注册
触发点：启动 setup 注册持久化 `hotkey`；设置保存时更新快捷键；系统级按键按下
客户端文件：`src/frontend/components/HotkeySettings.svelte`、`HotkeyInput.svelte`、`SettingsPanel.svelte`（只编辑和保存）
客户端函数或事件：设置保存 → `save_settings`；后端注册回调
API/服务端入口：保存时的 `save_settings`/`sync_settings_hotkey`；预留给前端的 `update_global_hotkey`
服务端核心文件：`src-tauri/src/hotkey/global_hotkey.rs`、`commands/settings_hotkey.rs`、`commands/hotkey.rs`、`app_setup_hotkey.rs`、`window/window_control.rs`
数据影响：设置变化时写入 `settings.json` 的 `hotkey`；系统注册表/平台快捷键注册状态
状态变化：热键变化时先注销全部已注册快捷键，再注册新键；失败尝试恢复旧键并返回错误；按键按下时切换窗口（显示分支恢复最小化）。启动注册失败被忽略
关联功能：`SETTINGS_002`、`WINDOW_001`
风险等级：中到高（热键占用会阻止设置保存并回滚；启动注册失败无 UI 提示；`translateHotkey`/`clearHotkey` 只在前端输入框聚焦时生效，不是全局热键）
验证方式：保存一个未被占用的组合键后，在任意窗口按下，预期切换主窗口显示；使用系统已占用组合键保存，预期提示错误且旧键仍工作；重启后预期新键继续有效
状态：已实现

### WINDOW_003 托盘图标显示并置前与菜单切换窗口

FLOW_ID：WINDOW_003
功能名称：通过托盘图标显示并置前主窗口，或通过托盘菜单切换主窗口
入口：系统托盘图标；托盘菜单「显示/隐藏」
触发点：鼠标左键抬起；点击菜单项 `show`
客户端文件：不适用（完全由后端托盘事件处理）
客户端函数或事件：不适用
API/服务端入口：Tauri 托盘事件，无前端 invoke
服务端核心文件：`src-tauri/src/tray/app_tray.rs`、`tray_menu.rs`、`tray_menu_event.rs`、`tray_icon_event.rs`、`tray_show_action.rs`、`window/window_control.rs`
数据影响：不写设置或历史
状态变化：左键点击图标始终显示并置前：恢复最小化、显示并聚焦，不隐藏、不重复创建窗口；菜单「显示/隐藏」仍按可见且聚焦则隐藏，否则显示；图标左键不直接弹出菜单（`show_menu_on_left_click(false)`）
关联功能：`WINDOW_001`、`STARTUP_001`
风险等级：低（托盘事件依赖系统托盘可用性）
验证方式：在窗口隐藏、最小化或被其他窗口遮挡时左键单击托盘图标，预期恢复同一个主窗口并置前；窗口已显示时再次点击仍保持显示，不隐藏；通过菜单「显示/隐藏」仍可切换显示状态；若托盘未显示，确认应用是否仍在运行
状态：已实现

### WINDOW_004 从托盘打开设置页

FLOW_ID：WINDOW_004
功能名称：托盘「设置」显示窗口并切换到设置视图
入口：托盘菜单「设置」
触发点：点击托盘菜单项 `settings`
客户端文件：`src/frontend/components/AppOpenSettingsListener.svelte`、`services/openSettingsEventApi.ts`、`stores/appState.ts`
客户端函数或事件：监听 `open-settings` → `activeView.set("settings")`
API/服务端入口：Tauri 事件 `open-settings`
服务端核心文件：`src-tauri/src/tray/tray_menu_event.rs`、`tray_settings_action.rs`、`window/window_control.rs`
数据影响：不读取或写入设置；设置页使用当前 store
状态变化：后端先显示（含恢复最小化）并聚焦窗口，再发射事件；前端 listener 把主视图切为设置；事件无有效 payload；不重新加载设置
关联功能：`NAV_001`、`SETTINGS_001`
风险等级：低（若前端监听尚未注册则只显示窗口，不会切页；浏览器预览无托盘）
验证方式：从翻译页或历史页点击托盘「设置」，预期窗口显示并进入设置页；启动后立即点击时确认事件是否被接收
状态：已实现

### WINDOW_005 关闭窗口时隐藏或最小化

FLOW_ID：WINDOW_005
功能名称：拦截关闭请求，按设置隐藏到托盘或最小化
入口：主窗口关闭按钮；其他触发 `WindowEvent::CloseRequested` 的操作
触发点：窗口收到关闭请求
客户端文件：不适用
客户端函数或事件：不适用
API/服务端入口：Tauri 窗口事件
服务端核心文件：`src-tauri/src/app_window_event.rs`、`app_window_close_event.rs`、`window/window_control.rs`、`window/window_position_memory.rs`、`window/window_size_memory.rs`、`commands/settings.rs`
数据影响：若 `rememberWindowPosition` 为真，读取窗口外坐标并更新 `settings.json` 的窗口位置；若 `rememberWindowSize` 为真，读取窗口物理内部宽高并更新 `windowWidth`/`windowHeight`；读取 `closeAction`
状态变化：阻止真正关闭；`closeAction == "minimize"` 时最小化，否则隐藏；关闭时在隐藏/最小化前尝试保存窗口位置与尺寸
关联功能：`SETTINGS_002`（关闭行为与位置/尺寸设置）、`WINDOW_006`（托盘退出是真正退出路径）、`WINDOW_008`
风险等级：中（用户以为关闭实际仍驻留；位置/尺寸保存需要设置文件已存在且启用记忆）
验证方式：关闭按钮选择「隐藏到托盘」，预期窗口消失但托盘仍在；选择「最小化到任务栏」，预期任务栏最小化；启用位置记忆后移动窗口再关闭，检查设置文件中的坐标；启用尺寸记忆后调整窗口大小再关闭，检查 `windowWidth`/`windowHeight`
状态：已实现

### WINDOW_006 从托盘退出应用

FLOW_ID：WINDOW_006
功能名称：保存窗口位置与尺寸后退出进程
入口：托盘菜单「退出」
触发点：点击托盘菜单项 `quit`
客户端文件：不适用
客户端函数或事件：不适用
API/服务端入口：Tauri 托盘菜单事件
服务端核心文件：`src-tauri/src/tray/tray_menu_event.rs`、`tray_quit_action.rs`、`window/window_position_memory.rs`、`window/window_size_memory.rs`
数据影响：按设置和文件存在情况保存主窗口坐标与物理内部宽高
状态变化：可选保存位置与尺寸后调用 `app.exit(0)`，进程结束
关联功能：`WINDOW_005`、`WINDOW_008`
风险等级：低（退出前不另行确认；若关闭行为为隐藏，用户可能不知道需经托盘退出）
验证方式：开启位置/尺寸记忆并移动、调整窗口，从托盘点退出，预期进程结束且重启后恢复到退出前位置与大小
状态：已实现

### WINDOW_007 窗口置顶与失焦行为

FLOW_ID：WINDOW_007
功能名称：应用/取消主窗口置顶
入口：设置页「窗口置顶」复选框
触发点：保存设置时应用；启动 setup 时应用；窗口失焦时取消
客户端文件：`src/frontend/components/WindowSettings.svelte`、`SettingsPanel.svelte`
客户端函数或事件：保存设置 → `save_settings`；后端 `apply_always_on_top`
API/服务端入口：Tauri command `save_settings`；窗口事件 `Focused(false)`
服务端核心文件：`src-tauri/src/commands/settings.rs`、`commands/settings_window.rs`、`app_window_focus_event.rs`、`app_setup_window.rs`、`config/app_settings_normalize.rs`
数据影响：写入/读取 `settings.json` 的 `alwaysOnTop`；当前读取归一化会强制写为 `false`
状态变化：保存后当前会话调用 `set_always_on_top`；窗口失焦后取消置顶；重启后由于归一化，置顶状态不会保留
关联功能：`SETTINGS_002`、`STARTUP_001`
风险等级：中（设置保存后当次生效但重启丢失；与界面提供的持久化预期不一致，需确认设计意图）
验证方式：设置页勾选置顶并保存，预期当前窗口保持置顶；点击其他窗口使其失焦，预期置顶取消；重启后检查置顶与设置文件，预期当前实现为不置顶（待确认）
状态：部分实现；存在待确认的持久化行为

### WINDOW_008 记住并恢复主窗口大小

FLOW_ID：WINDOW_008
功能名称：保存主窗口宽高并在下次启动恢复
入口：设置页「记住上次窗口大小」复选框；主窗口 Resized 事件；关闭请求；托盘退出
触发点：勾选并保存设置；拖动窗口边缘调整大小；关闭主窗口；托盘退出；应用启动
客户端文件：`src/frontend/components/WindowSettings.svelte`、`SettingsPanel.svelte`
客户端函数或事件：保存设置 → `persistSettings` → `save_settings`；用户调整窗口由后端事件处理
API/服务端入口：Tauri command `save_settings`；Tauri 窗口事件 `WindowEvent::Resized`；Tauri setup（非 command）
服务端核心文件：`src-tauri/src/window/window_size_memory.rs`、`window/window_control.rs`、`window/mod.rs`、`app_window_event.rs`、`app_setup_window.rs`、`app_run.rs`、`tray/tray_quit_action.rs`、`commands/settings.rs`、`storage/settings_store.rs`、`config/app_config.rs`
数据影响：读取/写入 `settings.json` 的 `rememberWindowSize`、`windowWidth`、`windowHeight`；尺寸写入只替换这两个字段并保留其他设置
状态变化：启用并保存后，`Resized` 在 300ms 无新尺寸事件后写入物理内部宽高（0 尺寸与最小化跳过）；关闭请求、托盘退出、保存设置后以及 `RunEvent::Exit`（含系统关机）时立即补存当前宽高；启动时在隐藏状态下按保存的物理内部宽高调用 `set_size`。关闭选项后不再保存/恢复，但保留已存字段；无有效保存值时使用默认 520×480
关联功能：`SETTINGS_001`、`SETTINGS_002`、`STARTUP_001`、`WINDOW_005`、`WINDOW_006`
风险等级：中（涉及本地设置写入、最小化/多 DPI 尺寸与关机前落盘时机）
验证方式：开启并保存该选项，拖动窗口边缘放大，等待落盘并检查 `settings.json` 的 `windowWidth`/`windowHeight`；关闭窗口或托盘退出后重启，确认恢复相同物理内部宽高；关闭该选项后重启确认使用默认大小；最小化后检查保存值未被 0 或异常值覆盖
状态：已实现；v0.4.0 已发布（任务 013、014）；实机恢复仍待人工验证
