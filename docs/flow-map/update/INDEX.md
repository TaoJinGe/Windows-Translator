# 功能详细索引：软件更新

覆盖范围：设置页当前版本显示、手动检查更新、前往 GitHub Releases 下载。上级：[功能地图总索引](../INDEX.md)。

### UPDATE_001 手动检查更新并打开下载页

FLOW_ID：UPDATE_001
功能名称：检查 GitHub Releases 最新稳定版并打开官方下载页
入口：设置页「更新」区域
触发点：页面挂载时读取当前版本；点击「检查更新」；发现更新后点击「打开下载页」
客户端文件：`src/frontend/components/UpdateSettings.svelte`、`SettingsPanel.svelte`、`src/frontend/services/getAppVersionApi.ts`、`checkForUpdatesApi.ts`、`openReleasePageApi.ts`、`src/frontend/types/update.ts`
客户端函数或事件：`UpdateSettings.loadVersion` → `get_app_version`；`check` → `check_for_updates`；`openRelease` → `open_release_page`
API/服务端入口：Tauri commands `get_app_version`、`check_for_updates`、`open_release_page`
服务端核心文件：`src-tauri/src/commands/update.rs`、`src-tauri/src/update.rs`、`src-tauri/src/app_opener_plugin.rs`、`src-tauri/src/app_run.rs`、`src-tauri/src/commands/mod.rs`
数据影响：不读写设置或历史；每次检查向 `https://api.github.com/repos/TaoJinGe/Windows-Translator/releases/latest` 发起 GET 请求；不发送 API Key 或 GitHub Token
状态变化：挂载后读取当前版本；检查中禁用按钮并显示「正在检查更新…」；成功后填入更新信息，按 SemVer 提示有更新或已是最新；发现更新时出现「打开下载页」按钮；错误时显示可读错误并保持旧状态可用
关联功能：无（独立更新流程，不修改设置或翻译状态）
风险等级：中（依赖 GitHub 网络与未认证 API 速率限制；只打开发布页，需要用户手动下载安装；当前安装包未签名）
验证方式：启动设置页应显示当前版本；在无正式 Release 时检查应提示暂无版本；发布 `v0.1.0` 后点击检查应提示已是最新版本；版本比较与 URL 白名单由 Rust 单元测试覆盖；发布后运行默认忽略的真实 GitHub API 测试；点击「打开下载页」应调用系统浏览器且非当前仓库 URL 被拒绝
状态：已实现；v0.1.0 已发布，验证记录见任务 002
