# 003 安装版自动更新与 v0.2.0 发布

目标：把 Windows Translator 从便携 EXE 改为 NSIS 安装版，接入 Tauri 官方 Updater，使设置页可以检查更新、下载并安装、自动覆盖旧版本并重启；生成本地更新签名密钥，完成本地 CI 并通过 GitHub Releases 发布 v0.2.0。

规则基线：AI Coding Rules v2.5；本任务适用规则第 0、2、3、4、5、6、7、8、11、13 节。内部文档使用简体中文。

授权依据：用户明确确认「切换为安装版并发布 v0.2.0」，并同意生成更新签名密钥——公钥写入项目配置，私钥只保存在本机用户目录且不提交到 Git。此授权覆盖本次安装版改造、v0.2.0 的代码提交与 `main` 推送、标签和 GitHub Release 创建，以及完成发布所需的本地 CI 和产物校验；不授权自动启动检查、长期自动发布或推送后联动发版。

起始状态：本地 `main` 与 `origin/main` 为 `03a813f`，已发布 `v0.1.0`，资产为便携 EXE、MSI 和校验和；当前设置页只检查 GitHub API 版本并打开下载页。

目标行为：
- 新版本只提供 Windows x64 NSIS 安装包，不再发布便携 EXE 或 MSI。
- 设置页查看当前版本并手动检查更新；发现新版本后由用户点击「下载并安装更新」。
- 更新器从当前仓库 `releases/latest/download/latest.json` 读取版本与安装包，校验更新签名后在用户安装目录内覆盖旧版本，并自动重启应用。
- 安装模式为 `currentUser`，更新安装模式为 `passive`；不使用管理员权限、不产生第二个应用 EXE 文件。
- 私钥保存在用户主目录 `.tauri/windows-translator.key`，不进入 Git；本机口令用 Windows DPAPI 加密保存在同目录 `.pass` 文件，构建和发布脚本读取口令后通过环境变量传给 Tauri，缺失时明确失败。公钥写入 `src-tauri/tauri.conf.json`。

验收：
- 设置页更新区能显示版本、检查更新、显示新版本、下载进度、安装阶段和可读错误；浏览器预览不发起真实更新。
- 新版本通过官方 `tauri-plugin-updater` 和 `@tauri-apps/plugin-updater` 检查并安装，不再依赖自定义 GitHub API 版本命令或打开浏览器下载页。
- 项目构建目标只生成 NSIS 安装包及其更新签名；`latest.json` 的版本、平台键、签名和实际安装包 URL 一致。
- `package.ps1`、`ci.ps1` 和 `release.ps1` 适配安装版与更新签名，且不会把更新私钥写入仓库或日志。
- 本地 CI 通过，生成安装包、`.sig`、`latest.json`、`SHA256SUMS.txt`，校验和与签名可复核。
- v0.2.0 标签和 Release 指向已推送的 `main`；README、产品/技术设计、代码地图、功能地图和项目属性与实际一致。
- 发布说明明确 v0.1.0 便携版需要手动安装 v0.2.0 一次，之后由安装版自动覆盖更新；明确区分更新包签名和 Windows 代码签名状态。

- [x] 读取规则、当前设计、源码与发布状态，确认官方 Updater 的 Windows 安装模式
- [x] 重写更新技术设计并建立本任务
- [x] 生成更新签名密钥并安全保存公钥/私钥（含 DPAPI 加密口令）
- [x] 配置 NSIS 安装版、Updater 插件、签名和权限
- [x] 替换设置页更新逻辑与前端服务，移除旧下载页流程
- [x] 更新打包、本地 CI、发布脚本和项目说明
- [x] 同步代码地图、功能地图、产品/技术设计与项目属性
- [x] 运行本地 CI，验证安装包、更新签名、latest.json 和校验和
- [x] 提交并推送代码，发布 v0.2.0 标签与 GitHub Release
- [x] 核验远端提交、标签、资产、latest.json 和发布说明，归档任务并报告剩余风险

验证结果（2026-12-16）：

- 实现提交 `0a45bc20b3260d39b64f4abbf086e2a35a9abd42` 已推送，标签 `v0.2.0` 指向该提交。发布脚本在提交上运行完整本地 CI：`npm ci`、Vite 构建、Rust 测试 10 个通过、NSIS 打包及更新签名均成功。
- 构建环境说明：本机从 GitHub 下载 Tauri 固定 NSIS 3.11 工具链时连接失败，Tauri 打包缓存改用本机 NSIS 3.13；Tauri 要求的 `nsis_tauri_utils.dll` 为官方 v0.5.3，SHA-1 与 CLI 要求 `75197FEE3C6A814FE035788D1C34EAD39349B860` 一致。该缓存不在仓库中。
- 更新私钥位于用户目录 `.tauri/windows-translator.key`，使用口令保护；口令由 Windows DPAPI 加密保存在同目录 `.pass`，构建和发布脚本自动读取。公钥写入 `src-tauri/tauri.conf.json`，已核对与 `.pub` 一致；私钥和口令不在仓库、Release 或任务记录中。
- GitHub Release：[v0.2.0](https://github.com/TaoJinGe/Windows-Translator/releases/tag/v0.2.0)。远端 Release 非草稿、非预发布，当前 Latest 为 `v0.2.0`；附注标签 `v0.2.0` 对象为 `786328e1626bceeeaa770b26f106deaea30c8ac7`。
- 实际资产：`windows-translator-setup-0.2.0-x64.exe` 3,472,376 字节，SHA-256 `1d097ce2478e8b1003caaeea3f9af09012a747297f3d9f61f64f9efbf2a229f6`；`.sig` 432 字节，SHA-256 `c7e2575fb8242fd1f1b429dc0826afbce38bfe517e4a25ee473128aee2c182e1`；`latest.json` 4,226 字节，SHA-256 `70216f05a3f4f5d4c10c0c740e10a4d74ba638ef0c2ae73266762faf83c4cb35`；`SHA256SUMS.txt` 295 字节，SHA-256 `9c32cc5735a9941d212b98701ea3b79124a281d93d9ba86a21dd17aca85527e0`。
- 远端重新下载资产并按 `SHA256SUMS.txt` 核对通过；`releases/latest/download/latest.json` 可访问，`version` 为 `0.2.0`、`notes` 为字符串、平台键为 `windows-x86_64`，清单中的签名与实际 `.sig` 一致，URL 指向安装包。安装程序 Windows Authenticode 状态为 `NotSigned`；Tauri 更新签名已生成。
- 发布后核验发现首次生成的 `latest.json` 被 Windows PowerShell 的 `Get-Content` 提供程序属性污染，`notes` 被序列化成对象且文件约 109 MB。已修正 `scripts/release.ps1` 使用 .NET 文件读取并校验清单字段和大小，重新生成后用 `gh release upload --clobber` 替换了 `latest.json` 与 `SHA256SUMS.txt`；标签、安装程序和 `.sig` 未改动。
- 迁移说明：v0.1.0 曾同时提供 MSI 与便携 EXE；有过旧 MSI 安装的用户应先卸载旧 MSI 再安装 v0.2.0，避免旧 MSI 与新 NSIS 安装并存。该说明已写入 README、v0.2.0 发布说明和迁移相关设计。
- 剩余风险：尚未在独立机器上执行一次从已安装 v0.2.0 到更高版本的完整应用内覆盖升级；当前验证覆盖了安装包、签名、清单、最新版本检查和远端发布。Windows 安装程序仍未配置 Authenticode 代码签名；`npm audit` 仍有 5 个 high 级构建依赖告警。后续实机升级验证和这些已知项需另行处理。
