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
| `settingsVersion` | `2` | 设置版本；读取时归一化为当前版本 |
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
| `launchAtStartup` | `false` | 是否开机自启动 |
| `rememberWindowPosition` | `false` | 是否记录并恢复窗口位置 |
| `windowPositionX` | `null` | 已保存窗口 X 坐标（物理像素） |
| `windowPositionY` | `null` | 已保存窗口 Y 坐标（物理像素） |
| `closeAction` | `tray` | 关闭请求行为：`tray` 隐藏到托盘，`minimize` 最小化到任务栏 |

后端还存在 `defaultSourceLang`、`defaultTargetLang` 两个兼容字段，带 `skip_serializing`，当前不发送给前端；它们只在旧设置缺少 `defaultLanguagePair` 时参与兼容迁移。

### 归一化行为

读取设置时如果文件不存在，返回默认设置；存在则解析并执行归一化：

- 版本为 0、源语言为 `auto` 且目标语言为 `zh-CN` 的旧值会被迁移；
- 版本更新为 2；
- 源/目标语言为空时回退默认值；
- 默认语言对为空时尝试使用旧兼容字段，否则回退 `zh-CN|en`；不合法时回退；
- `alwaysOnTop` 当前会被无条件设置为 `false`。

读取失败的设置不会自动重写；启动时该错误会回退默认设置，翻译命令则会返回错误。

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
| `show_main_window` | 无 | 空 | 显示并聚焦窗口 |
| `hide_main_window` | 无 | 空 | 隐藏窗口 |
| `get_app_version` | 无 | 当前应用版本字符串 | 设置页显示当前版本 |
| `check_for_updates` | 无 | 更新检查结果 | 查询当前仓库最新稳定 GitHub Release 并与当前版本比较 |
| `open_release_page` | `url` | 空 | 校验 URL 后打开系统默认浏览器 |

### 后端注册但当前前端未调用

- `toggle_main_window`：窗口可见且聚焦时隐藏，否则显示。
- `update_global_hotkey`：直接更新全局快捷键；当前前端只在保存设置时通过 `save_settings` 链路更新。

### 后端发出的事件

- `translation-stream`：payload 为 `{ requestId, delta, done }`；增量事件 `done=false`，完成时发空 `delta` 且 `done=true`。前端当前不消费 `done`。
- `open-settings`：无有效 payload；托盘「设置」先显示窗口再发送，前端监听并切换到设置页。

### 浏览器预览降级

非 Tauri 环境中，设置读取返回默认设置，设置保存原样返回，历史读取返回空数组，窗口/历史清空/剪贴板命令无操作，事件监听返回空取消函数。浏览器环境下的译文复制改用 `navigator.clipboard`，但 `translate_text` 没有降级，会调用失败。读取应用版本返回空字符串；检查更新和打开下载页会返回仅在桌面应用可用的错误，设置页显示相应提示。

## 外部翻译接口

- 地址：`{apiBaseUrl}/chat/completions`，拼接前去除末尾斜杠。
- 认证：`Authorization: Bearer {apiKey}`。
- 请求体：模型、`temperature: 0.2`、可选 `stream: true`、一条 system 消息和一条 user 消息。
- system 提示词要求只输出最终译文、不解释、不输出 `<think>` 思考内容、保留格式；目标语言为 `auto` 时按默认互译语言对选择方向。
- 非流式响应取第一个 choice 的 message content，清理思考区块后返回；流式只解析 `data:` 行中的 `choices[].delta.content`，忽略 `[DONE]`。
- 错误统一返回可读字符串，前端再按 API Key、网络、HTTP 状态、流格式和空结果映射为中文提示。

## 外部更新接口

- 地址：`GET https://api.github.com/repos/TaoJinGe/Windows-Translator/releases/latest`。
- 请求由 Rust 后端发送，使用 `Windows-Translator/{当前版本}` User-Agent、`Accept: application/vnd.github+json` 和 15 秒超时；不发送 API Key 或 GitHub Token。
- 只使用最新稳定 Release；预发布和草稿不会由该接口返回。
- 读取 `tag_name` 与 `html_url`；标签去掉前导 `v` 后用 SemVer 解析，仅当最新版本严格大于当前版本时返回 `updateAvailable: true`。
- 返回字段：`currentVersion`、`latestVersion`、`updateAvailable`、`releaseUrl`。
- 404 表示暂无正式版本，403/429 表示 GitHub API 受限，其他非成功状态显示 HTTP 状态码；网络错误和无效响应返回可读错误。
- 打开发布页前校验 URL 必须是 HTTPS、主机为 `github.com`、路径位于 `/TaoJinGe/Windows-Translator/releases/` 下；校验失败不打开外部链接。
- 更新检查不读写设置或历史，不下载安装包，也不执行任何远端文件。

## 敏感数据

当前 `apiKey` 保存在本地 `settings.json` 中，没有额外的应用层加密。文档、日志、任务清单和提交中不得写入真实密钥；如需改进存储安全，应另立开发任务评估系统凭据存储方案。
