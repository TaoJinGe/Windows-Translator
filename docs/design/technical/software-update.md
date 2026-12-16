# 软件更新检查与发布

状态：已实现并发布 v0.1.0（任务 002）。本方案只实现「设置页手动检查更新并打开下载页」，不实现自动下载或自动安装。

## 目标与边界

- 用户在设置页可以查看当前版本，主动检查 GitHub 上是否存在更新的稳定版本。
- 发现新版本时给出提示，并打开当前仓库的 GitHub Releases 页面，由用户自行下载安装包。
- 不自动在启动时检查，不后台轮询，不下载或执行任何文件，不替换正在运行的程序。
- 发布授权与日常开发授权分离；安装「检查更新」能力不自动授权后续正式发布。

## 可信更新源

- 唯一可信源：[TaoJinGe/Windows-Translator 的 GitHub Releases](https://github.com/TaoJinGe/Windows-Translator/releases)。
- 检查接口：`GET https://api.github.com/repos/TaoJinGe/Windows-Translator/releases/latest`，返回最新非草稿、非预发布的稳定 Release。
- 请求使用 HTTPS，由 Rust 后端直接发起；不携带应用用户的 API Key 或访问令牌。
- 请求带正确的 User-Agent 和 15 秒超时；不自动重试，避免在未知网络状态下反复请求。
- 404 表示暂无正式版本；403/429 表示 GitHub API 受限；其他非成功状态显示 HTTP 状态码。

## 版本比较

- 应用当前版本来自 Rust 包版本（`0.1.0`），与 `package.json`、`tauri.conf.json`、`Cargo.toml` 保持一致。
- Release 标签使用 SemVer 格式 `vX.Y.Z`；比较前去掉前导 `v`，用 `semver` 解析。
- 仅当最新版本严格大于当前版本时标记为有更新；相同或更旧版本显示「已是最新版本」。
- 解析失败的标签或当前版本返回错误，不猜测版本。

## 后端接口

- `get_app_version`：返回当前应用版本字符串。
- `check_for_updates`：请求 GitHub Releases API，返回 `currentVersion`、`latestVersion`、`updateAvailable`、`releaseUrl`。
- `open_release_page`：校验 URL 后通过 Tauri opener 插件打开系统默认浏览器。
- URL 校验要求：HTTPS、主机 `github.com`、路径位于 `/TaoJinGe/Windows-Translator/releases/` 下；拒绝其他地址，避免将前端参数变成任意 URL 打开能力。

## 前端行为

- 设置页新增「更新」区域，挂载时读取当前版本，不发起网络请求。
- 「检查更新」按钮主动调用后端；检查中禁用按钮并显示状态。
- 有更新时显示新版本号与「打开下载页」按钮；该按钮只打开已验证的 Release URL。
- 已是最新、无发布、API 受限、网络失败分别显示可读中文提示。
- 桌面应用之外（Vite 浏览器预览）不提供真实更新检查，并提示仅在桌面应用中可用。

## 发布流程

- 发布策略为手动；本次 `v0.1.0` 由用户单次授权，不启用「推送后自动发版」。
- 本地 CI 入口为 `scripts/ci.ps1`：安装依赖、运行 Rust 测试并打包 Windows 产物。
- 发布脚本 `scripts/release.ps1` 核验版本、发布说明、工作区和远端，运行本地 CI，生成 `SHA256SUMS.txt`，创建并推送标签，再上传 GitHub Release。
- Windows 产物包含 MSI 安装包和绿色 EXE；不把安装包提交到 Git。发布说明通过 GitHub Release 页面与 `docs/releases/v0.1.0.md` 维护。
- GitHub 会把上传资产名中的空格规范化为点；发布说明、`SHA256SUMS.txt` 和发布验证必须使用上传后的实际资产名。
- 未配置代码签名证书，Release 说明必须如实标注未签名，不宣称已签名。
- 发布后核对标签指向的提交、Release URL、资产文件名、大小与 SHA-256，以及远端 `main` 与本地一致。

## 失败处理与验收

- GitHub API 不可用、超出速率限制或网络失败时，保留当前版本并显示错误；不把检查失败当作「已是最新」。
- Release 创建失败时保留本地提交和已推送标签，不重复创建版本、不移动标签；先核对远端再安全重试。
- 自动测试覆盖版本比较、标签解析和 URL 白名单；发布后运行真实 API 检查作为额外验证。
- 验收不包含自动安装、自动重启、差分更新或代码签名。
