# 数据与接口

## 本地文件

后端通过 Tauri `app_config_dir()` 取得应用配置目录并确保其存在；该目录下当前有两个 JSON 文件：

- `settings.json` —— 应用设置。
- `history.json` —— 翻译历史数组。

文件路径逻辑在 `src-tauri/src/storage/paths.rs`；读写分别由 `settings_store.rs` 和 `history_store.rs` 实现。设置写入采用格式化 JSON；窗口位置更新只替换坐标字段，保留其他字段。

## 设置模型

前端 `AppSettings` 与后端结构通过 camelCase 对齐。当前字段和默认值如下：

| 字段 | 默认值 | 用途/当前行为 |
| --- | --- | --- |
| `settingsVersion` | `4` | 设置版本；读取时归一化为当前版本 |
| `apiBaseUrl` | `https://api.openai.com/v1` | OpenAI 兼容 API 前缀；请求时拼接 `/chat/completions` |
| `apiKey` | 空字符串 | Bearer Token；当前以普通字段保存在本地设置 JSON |
| `model` | `gpt-4o-mini` | 请求模型名 |
| `sourceLang` | `auto` | 当前源语言 |
| `targetLang` | `auto` | 当前目标语言 |
| `defaultLanguagePair` | `zh-CN|en` | 默认互译语言对；目标语言为 `auto` 时决定自动目标语言规则 |
| `hotkey` | `Ctrl+Alt+T` | 系统级全局快捷键，显示/隐藏主窗口 |
| `translateHotkey` | `Ctrl+Enter` | 原文输入框聚焦时的页面快捷键 |
| `clearHotkey` | `Ctrl+Backspace` | 原文输入框聚焦时的页面快捷键 |
| `alwaysOnTop` | `false` | 窗口置顶；当前读取时会被强制归一化为 `false` |
| `streamOutput` | `false` | 是否启用流式翻译 |
| `launchAtStartup` | `false` | 是否开机自启动；独立持久化，`silentStartup` 开启时也可取消 |
| `silentStartup` | `false` | 静默启动；勾选时前端会同时勾选开机自启动（可再取消），开机自启只在托盘运行，手动启动默认也只驻留托盘 |
| `showMainWindowOnManualLaunch` | `false` | 静默启动开启时，手动启动是否直接显示主窗口；不影响开机启动、托盘和快捷键唤出 |
| `rememberWindowPosition` | `false` | 是否记录并恢复窗口位置 |
| `windowPositionX` | `null` | 已保存窗口 X 坐标（物理像素） |
| `windowPositionY` | `null` | 已保存窗口 Y 坐标（物理像素） |
| `rememberWindowSize` | `false` | 是否记录并恢复主窗口大小 |
| `windowWidth` | `null` | 已保存主窗口物理内部宽度（像素） |
| `windowHeight` | `null` | 已保存主窗口物理内部高度（像素） |
| `closeAction` | `tray` | 关闭请求行为：`tray` 隐藏到托盘，`minimize` 最小化到任务栏 |

后端还存在 `defaultSourceLang`、`defaultTargetLang` 两个兼容字段，带 `skip_serializing`，当前不发送给前端；它们只在旧设置缺少 `defaultLanguagePair` 时参与兼容迁移。

### 归一化行为

读取设置时如果文件不存在，返回默认设置；存在则解析并执行归一化：

- 版本为 0、源语言为 `auto` 且目标语言为 `zh-CN` 的旧值会被迁移；
- 版本更新为 4；
- 源/目标语言为空时回退默认值；
- 默认语言对为空时尝试使用旧兼容字段，否则回退 `zh-CN|en`；不合法时回退；
- `launchAtStartup` 与 `silentStartup` 分别持久化，读取和保存时互不改写；
- `alwaysOnTop` 当前会被无条件设置为 `false`。

读取失败的设置不会自动重写；启动时该错误会回退默认设置，翻译命令则会返回错误。

### 窗口大小记忆

- `rememberWindowSize` 默认 `false`。开启后，`Resized` 事件在 300ms 无新事件后把主窗口的物理内部宽高写入 `windowWidth`、`windowHeight`；宽或高为 0 以及窗口最小化时跳过。关闭主窗口、托盘退出、`save_settings` 成功写入后以及 Tauri `RunEvent::Exit`（含系统关机路径）会立即补存当前宽高；`settings_store` 对设置文件整段读写加互斥锁，避免后台尺寸写入与设置保存并发覆盖。
- 启动时若 `rememberWindowSize` 已开启且保存了有效的宽高，setup 在隐藏状态下按该物理内部宽高调用 `set_size`，随后仍按 `rememberWindowPosition` 恢复位置；任一项缺省时保持默认 520×480 或默认位置。
- 尺寸写入与位置写入一样只替换 `settings.json` 中对应字段，保留其他设置。取消 `rememberWindowSize` 后不再恢复或保存宽高，但不清除已存字段；重新开启后会在下一次调整/关闭/保存时覆盖。

## 启动来源与主窗口自动显示

- 开机自启动插件注册的命令携带 `--autostart` 参数；启动参数含该标记视为开机启动，否则视为手动启动。程序路径本身不参与参数匹配。
- `should_show_main_window_on_startup` 无参数，返回布尔值；它读取当前设置和启动来源，不写设置、不改变窗口或托盘状态。
- 静默启动关闭时，任何来源都返回 `true`；静默启动开启时，开机启动始终返回 `false`，手动启动仅在 `showMainWindowOnManualLaunch` 为 `true` 时返回 `true`。
- 前端启动加载完成后调用该命令；返回 `false` 时保持主窗口初始隐藏，托盘仍已创建。读取或查询失败时前端记录错误并回退为显示主窗口。
- 托盘左键、托盘「设置」、托盘「显示/隐藏」与全局快捷键仍可直接显示主窗口，不受启动可见性结果限制。

## 历史模型

每条记录包含：

- `id`：UUID v4
- `sourceText`、`translatedText`
- `sourceLang`、`targetLang`
- `model`
- `createdAt`：UTC RFC3339 时间

历史存储最多 50 条，新记录插入头部；超过上限时截断。清空会写入空数组。读取不存在的文件返回空数组。

## Tauri 命令与事件

### 前端实际调用的命令

| 命令 | 参数 | 返回 | 用途 |
| --- | --- | --- | --- |
| `translate_text` | `request`：请求 ID、原文、源/目标语言 | 最终译文 | 翻译并异步追加历史 |
| `get_settings` | 无 | 设置 | 启动加载设置 |
| `save_settings` | `settings` | 保存后的设置 | 持久化设置并同步系统状态 |
| `get_history` | 无 | 历史数组 | 历史页读取 |
| `clear_history` | 无 | 空 | 清空历史 |
| `copy_to_clipboard` | `text` | 空 | 写入系统剪贴板 |
| `show_main_window` | 无 | 空 | 恢复最小化、显示并聚焦窗口 |
| `hide_main_window` | 无 | 空 | 隐藏窗口 |
| `should_show_main_window_on_startup` | 无 | 布尔值 | 按启动来源和静默启动设置决定启动时是否自动显示主窗口 |
| `prepare_update_installer` | `updateRid`、`onEvent` Channel | 暂存 ID | 通过公开 `Update::download` 下载并校验更新，写入临时安装程序并发送进度事件 |
| `launch_update_installer` | `stagingId` | 空 | 用 `ShellExecuteW` 以 `/UPDATE` 打开 NSIS 安装向导，不退出应用 |
| `discard_update_installer` | `stagingId` | 空 | 删除对应暂存安装程序并移除暂存记录 |

### 后端注册但当前前端未调用

- `toggle_main_window`：窗口可见且聚焦时隐藏，否则显示（显示分支恢复最小化）。
- `update_global_hotkey`：直接更新全局快捷键；当前前端只在保存设置时通过 `save_settings` 链路更新。

### 后端发出的事件

- `translation-stream`：payload 为 `{ requestId, delta, done }`；增量事件 `done=false`，完成时发空 `delta` 且 `done=true`。前端当前不消费 `done`。
- `open-settings`：无有效 payload；托盘「设置」先显示（含恢复最小化）并聚焦窗口再发送，前端监听并切换到设置页。

### 浏览器预览降级

非 Tauri 环境中，设置读取返回默认设置，设置保存原样返回，启动可见性查询返回 `true`，历史读取返回空数组，窗口/历史清空/剪贴板命令无操作，事件监听返回空取消函数。浏览器环境下的译文复制改用 `navigator.clipboard`，但 `translate_text` 没有降级，会调用失败。更新器检查、下载安装和版本读取依赖桌面环境，浏览器预览不提供真实更新操作。

## 外部翻译接口

- 地址：`{apiBaseUrl}/chat/completions`，拼接前去除末尾斜杠。
- 认证：`Authorization: Bearer {apiKey}`。
- 请求体：模型、`temperature: 0.2`、可选 `stream: true`、一条 system 消息和一条 user 消息。
- system 提示词要求只输出最终译文、不解释、不输出 `<think>` 思考内容、保留格式；目标语言为 `auto` 时按默认互译语言对选择方向。
- 非流式响应取第一个 choice 的 message content，清理思考区块后返回；流式只解析 `data:` 行中的 `choices[].delta.content`，忽略 `[DONE]`。
- 错误统一返回可读字符串，前端再按 API Key、网络、HTTP 状态、流格式和空结果映射为中文提示。

## 更新清单与签名

- 更新端点固定为 `https://github.com/TaoJinGe/Windows-Translator/releases/latest/download/latest.json`；由 Tauri Updater 插件发起 HTTPS 请求。
- `latest.json` 包含 `version`、`notes`、`pub_date` 和 `platforms.windows-x86_64`；平台项包含安装程序的 `url` 与本次构建 `.sig` 文件的完整内容 `signature`。
- 平台键为 `windows-x86_64`；安装程序 URL 指向当前标签下的 `windows-translator-setup-<版本>-x64.exe`，更新签名由 `tauri-plugin-updater` 使用 `src-tauri/tauri.conf.json` 的 `plugins.updater.pubkey` 校验。
- 应用通过 `@tauri-apps/api/app` 的 `getVersion` 读取当前版本；通过 `@tauri-apps/plugin-updater` 的 `check` 检查版本。下载与安装不再调用官方的 JS `download()`/`install()`：前端调用自定义 `prepare_update_installer` 使用公开 `Update::download` 下载并校验，随后用 `launch_update_installer` 启动向导；浏览器预览不提供这些操作。
- `prepare_update_installer` 将校验后的安装程序写入 `%TEMP%\windows-translator-update-<version>-<uuid>\windows-translator-setup-<version>-x64.exe`，仅把暂存 ID 返回前端；进度 Channel 的事件形状与官方 updater 的 `DownloadEvent` 一致（`Started`、`Progress`、`Finished`）。`UpdateInstallerStore` 在内存中保存暂存 ID 到路径的映射；重新检查、离页或丢弃时调用 `discard_update_installer` 清理文件，安装程序启动后不自动清理。
- `launch_update_installer` 通过 `ShellExecuteW` 以 `open` 和 `/UPDATE` 启动暂存的 NSIS 安装程序，不调用会执行 `process::exit(0)` 的官方 `install()`；应用保持运行，直到 NSIS 更新模式的 `Section Install` 开始执行时自动关闭主程序。`/P`、`/S`、`/R` 不使用，更新流程固定为 `basicUi`。
- 更新检查不读写设置或历史，不携带用户 API Key 或 GitHub Token，不自动在启动时执行。
- 更新失败（网络、下载或签名校验失败）时不运行安装程序；点击「安装」后保持应用运行并先打开 NSIS 向导，进入安装前才自动退出，随后尝试覆盖旧版本；应用本身没有差分更新或自动降级能力。用户在进入安装前取消向导时，应用保持运行。
- 更新器私钥只保存在构建机用户目录，不进入应用运行时配置；应用只持有公钥。

## 敏感数据

当前 `apiKey` 保存在本地 `settings.json` 中，没有额外的应用层加密。文档、日志、任务清单和提交中不得写入真实密钥；如需改进存储安全，应另立开发任务评估系统凭据存储方案。更新签名私钥同样不得写入应用配置、仓库、日志或 Release。
