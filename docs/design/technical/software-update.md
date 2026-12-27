# 安装版自动更新与发布

状态：已实现并发布；v0.2.0 首次作为安装版自动更新版本发布（任务 003），v0.2.1 修复托盘唤出与窗口缩放（任务 004），v0.2.2 已发布分步下载/安装与 NSIS 安装向导（任务 005），v0.2.3 已发布并调整安装器默认目录与权限（任务 006），v0.2.4 已发布盘符下拉修正（任务 007），v0.3.0 已发布静默启动与手动启动直接显示设置（任务 008、009），v0.3.1 已发布「手动启动直接显示」独立设置与「向导先出现、进入安装前才关闭应用」的更新顺序修正（任务 010、011），v0.4.0 已发布开机自启动取消修复与窗口大小记忆（任务 012、013、014）；发布及远程核验记录见对应任务。旧版 v0.1.0 只检查版本并打开 GitHub 发布页；当前实现为安装版，下载和安装分步进行，安装向导完成页启动新版本。

## 目标与边界

- 应用以 Windows NSIS 安装版交付，用户安装一次后，升级在同一安装目录内覆盖旧版本，不生成第二个需要启动的 EXE。
- 设置页显示当前版本并支持手动检查更新；发现新版本后由用户分别点击「下载更新」和「安装」，更新包经 Tauri 更新签名校验后暂存；点击安装先打开 NSIS 向导，进入安装前才自动退出应用。
- 不在启动时自动检查，不后台轮询，不在用户未点击的情况下下载或安装。
- 不提供差分更新、自动降级或自定义回滚；保留应用设置和翻译历史。
- 发布授权与日常开发授权分离；新增安装版自动更新能力不自动授予后续正式发布。

## 交付与安装模式

- 仅构建 Windows x64。`tauri.conf.json` 的打包目标从 MSI 改为 NSIS；v0.2.0 起 Release 不提供便携 EXE或 MSI。
- NSIS 安装模式自 v0.2.3 起为 `perMachine`（所有用户），安装和更新会触发 Windows UAC；卸载信息保存在 HKLM。
- 默认安装到 `D:\Program Files (x86)\Windows Translator`（D 为可用固定磁盘时），否则使用 `C:\Program Files (x86)\Windows Translator`。目录页提供盘符下拉框和「浏览...」按钮，并启用简体中文语言选择页；模板与迁移细节见 [Windows 安装器与自定义 NSIS 模板](installer.md)。
- 更新器 Windows 安装模式为 `basicUi`：安装器显示完整 NSIS 向导，包含安装目录页、安装页和完成页；插件传递 `/UPDATE`，不传 `/P` 或 `/R`，由完成页默认勾选的启动项启动新版本。
- 本地 `release/` 只复制一个带版本号的安装程序及其 `.sig`；GitHub Release 资产使用稳定的无空格名称，避免平台规范化文件名后再改链接。

## 更新源与版本规则

- 唯一正式更新源为当前仓库的 `https://github.com/TaoJinGe/Windows-Translator/releases/latest/download/latest.json`，由 Tauri Updater 插件通过 HTTPS 请求。
- `latest.json` 的 `version`、`notes`、`pub_date` 和 `platforms.windows-x86_64` 由本地发布脚本生成；`windows-x86_64` 的 `url` 指向本次上传的安装包，`signature` 是本次安装包 `.sig` 文件的完整内容。
- Tauri Updater 使用内置 SemVer 比较，仅在远端版本严格高于当前版本时返回更新；当前版本来自应用编译版本。
- 发布标签为 `vX.Y.Z`，与 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 保持一致。
- 更新检查与下载不携带用户 API Key、GitHub Token 或设置内容；端点固定为当前项目。

## 更新签名与信任

- Tauri Updater 强制校验更新包签名。公钥写入 `src-tauri/tauri.conf.json` 的 `plugins.updater.pubkey`，私钥文件仅保存在本机用户目录 `.tauri/windows-translator.key`。
- 私钥用于 `tauri build` 生成 NSIS 安装包的 `.sig` 更新签名；构建和发布脚本从 `TAURI_SIGNING_PRIVATE_KEY` 取得私钥路径或内容，缺失时停止。本机口令使用 Windows DPAPI 加密保存在用户目录，脚本读取后通过 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` 传入；私钥及密码不得写入仓库、文档、Release、日志或任务清单。
- 更新包签名用于 Tauri 更新器验证完整性，不等同于 Windows Authenticode 代码签名。当前没有配置 Windows 代码签名证书，安装器会如实标注未签名，Windows 可能显示未知发布者。
- 必须备份更新私钥；丢失后，已经安装的用户无法验证后续更新。公钥更换需要另立任务并设计迁移，不能靠覆盖 `latest.json` 绕过。

## 应用内行为

- 设置页「更新」区在挂载时通过 Tauri 核心 API 读取当前版本，不访问网络。
- 用户点击「检查更新」时调用官方 Updater 的检查接口；检查中禁用按钮。无更新显示当前版本已是最新；有更新显示版本号和「下载更新」。
- 用户点击「下载更新」后，前端调用 `prepare_update_installer`：Rust 使用公开 `Update::download` 下载并校验 `.sig`，把安装程序写入受控临时目录，通过 Channel 显示已下载字节数/百分比和校验状态；下载完成后按钮变为「安装」，不会自动安装；失败时显示可读错误并保留当前应用。
- 用户点击「安装」后，前端调用 `launch_update_installer`，Rust 以 ShellExecuteW 和 `/UPDATE` 打开 NSIS `basicUi` 向导，不退出当前应用；用户逐页继续向导，NSIS 在 `Section Install` 开头自动关闭正在运行的 `windows-translator.exe`，然后继续安装。完成页默认勾选启动新版本。应用内不额外启动浏览器或第二个应用。
- 取消、重新检查或离页时调用 `discard_update_installer` 清理暂存文件并关闭 Update 资源；安装程序已打开后离页不清理，保留重新打开安装程序或等待安装自动关闭应用的能力。浏览器预览只提示需在桌面应用中操作。
- 更新不修改 `settings.json`、`history.json` 和 API Key；安装失败不删除用户数据。

## 本地构建、CI 与发布

- `scripts/package.ps1` 调用 Tauri 构建 NSIS 安装包，复制单一安装程序及 `.sig` 到 `release/`，并清理临时构建缓存；不再复制便携 EXE 或 MSI。
- `scripts/ci.ps1` 执行 npm 依赖安装、前端构建、Rust 测试、清理调试缓存和安装版打包；提交与发布前必须通过。
- `scripts/release.ps1` 核验版本、发布说明、工作区、`main` 同步和 GitHub 认证，运行本地 CI，生成 `SHA256SUMS.txt` 与 `latest.json`，再推送标签并创建以该标签为最新版本的 GitHub Release。
- 发布资产为带版本号的 NSIS 安装程序、同版本 `.sig`、`latest.json`、`SHA256SUMS.txt`；不把更新私钥或本地缓存放入仓库或资产。
- 发布说明通过 GitHub Release 页面与 `docs/releases/vX.Y.Z.md` 维护，必须包含下载、安装、更新和安全说明，并直接链接真实附件。
- 发布后核对标签提交、远端 `main`、Release 是否为最新、资产文件、SHA-256、`latest.json` 中的签名/URL 与安装包一致，并核对安装程序的实际 Windows 签名状态。

## 迁移与失败处理

- v0.1.0 发布的 EXE 是便携版，自身没有安装版更新器；从 v0.1.0 迁移的用户需要手动下载并安装 `v0.2.0` 或更新版本一次，之后由安装版内的更新器自动覆盖更新。旧的便携 EXE 可由用户自行删除。
- v0.1.0 也曾提供 MSI；MSI 与 NSIS 安装器不共用卸载记录，曾安装旧 MSI 的用户应先卸载它，再安装 v0.2.0，避免两套安装并存。迁移说明写入 README 与 v0.2.0 发布说明。
- v0.2.2 及更早的 currentUser 安装由 v0.2.3 安装器在复制文件前自动静默卸载（保留设置与历史）；如果旧卸载器失败，安装器停止并提示手动卸载后重试。旧 MSI 不在此自动迁移范围内。
- 检查或下载失败时不运行未通过的安装包；安装器失败时报告错误，不宣称更新成功。旧 currentUser 安装迁移成功后会先被移除，若新安装随后失败，旧版本不会保留，但用户设置与历史仍在用户数据目录。
- 若 GitHub API 不可用或已被速率限制，GitHub Release 直链或已下载的发布资产仍可能可用；失败信息要区分网络/下载与签名校验。
- 发布失败时保留已推送提交和标签，不重复版本、不移动已发布标签；先核对远端 Release、资产和 `latest.json` 再安全补发或另发版本。

## 验收范围与限制

- 验收包含：构建/测试/打包、安装签名生成、latest.json 结构、校验和、Release 与资产核验、设置页源码路径检查。
- 验收不包含：Windows Authenticode 代码签名、差分更新、启动时自动检查、后台静默更新或自动降级。
- 实际在另一台机器上完成一次跨版本覆盖升级依赖发布后的安装与网络环境；如未进行，需要在任务记录中如实说明，不把构建通过等同于完整人工升级验证。
- 当前安装向导流程（点击「安装」→ 向导出现且应用保持运行 → 目录选择/继续 → 进入安装时应用自动退出并继续 → 完成页启动）尚未在实机上手工点击验证；发布后应补做。
- v0.2.3 的 perMachine UAC、可切换盘符的目录页和旧 currentUser 自动清理同样尚未在实机上点击验证；v0.2.4 的盘符下拉选择也尚未手工点击验证；v0.3.0 的真实 Windows 登录后开机自启、托盘常驻与手动启动显示规则同样尚未在实机上手动验收。验证前不要把构建成功等同于完整人工升级验收。
