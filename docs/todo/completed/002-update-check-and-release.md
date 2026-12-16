# 002 检查更新与 GitHub Releases 发布

目标：在设置页增加手动检查更新功能，补齐本地 CI 与打包校验流程，并把首个正式版本 `v0.1.0` 发布到当前 GitHub 仓库的 Releases。

范围：更新检查后端与前端、设置页更新区域、本地 CI/发布脚本、README、设计与地图同步、任务归档。不启用自动检查、自动下载或自动安装更新，不配置 GitHub Actions，不启用推送联动发布。

发布基线：起始提交 `2f5a7e7`，应用版本 `0.1.0`，无已发布正式版本，无本地或远端标签。目标版本按 SemVer 确定为 `v0.1.0`。

授权依据：用户明确要求增加检测更新功能、开启 GitHub Releases、在本地执行 CI 并推送到当前仓库的 Releases。此授权覆盖本次功能开发、本地验证、版本 `v0.1.0` 的标签和 Release 创建，以及完成该发布所必需的代码提交和 `main` 推送；长期自动发布、自动更新或自动安装仍未授权。

项目属性调整：安装包发布改为启用（Windows MSI/EXE，本地构建后上传 GitHub Releases）；软件自动更新保持禁用，仅支持在设置页手动检查并打开 Release 页面下载。

验收：
- 设置页显示当前版本，可手动检查 GitHub Releases 最新稳定版，经过 SemVer 比较后给出可用更新、已是最新或可读错误。
- 发现更新时可打开发布页；打开的 URL 限定为当前仓库的 HTTPS Release 页面，不下载或执行文件。
- 后端版本比较与 URL 校验有自动测试；真实 GitHub API 检查作为发布后的网络验证。
- 本地 CI 通过：安装依赖、Rust 测试、前端/Tauri 打包；生成 EXE、MSI 和 `SHA256SUMS.txt`。
- `v0.1.0` 标签与 Release 指向已推送的 `main` 提交；Release 包含 EXE、MSI、校验和及中文发布说明，并如实标注签名状态。
- README、产品/技术设计、两类地图和 todo 与实际实现一致。

- [x] 读取规则、设计、地图与相关源码，确认基线版本和发布状态
- [x] 编写更新检查设计与任务清单，更新项目属性
- [x] 实现 Rust 更新检查、版本命令、Release 页面打开及测试
- [x] 实现设置页更新区域与前端服务
- [x] 增加本地 CI 与发布脚本，更新 README 和发布说明
- [x] 同步代码地图、功能地图、设计文档
- [x] 运行本地 CI，验证产物与校验和
- [x] 提交并推送代码，创建并推送 `v0.1.0` 标签
- [x] 创建 GitHub Release，核验远端提交、标签、资产和发布说明
- [x] 归档本任务并记录验证结果与剩余风险

验证结果（2026-12-16）：

- 本地 CI 由 `scripts/ci.ps1` 在提交 `f2941ecfba600bdf761bce8337425f1e74ff4116` 上通过：npm 依赖安装、Vite 构建、Rust 测试（14 passed、1 ignored）、Windows 打包；生成 `release/windows-translator.exe`（12,206,080 字节）与 `release/Windows Translator_0.1.0_x64_en-US.msi`（4,091,904 字节），打包缓存已清理。
- 发布后运行默认忽略的真实网络测试 `update::tests::fetches_latest_release_from_github`，结果 1 passed，确认检查更新路径能读取已发布的 GitHub Release。
- GitHub Release：[v0.1.0](https://github.com/TaoJinGe/Windows-Translator/releases/tag/v0.1.0)，当前最新版本为 `v0.1.0`，非草稿、非预发布。
- 附注标签 `v0.1.0`（标签对象 `7708eeafdffc4f9730187a942489d7209ccad14a`）指向提交 `f2941ecfba600bdf761bce8337425f1e74ff4116`，与发布时远端 `main` 一致。
- Release 资产：`windows-translator.exe`、`Windows.Translator_0.1.0_x64_en-US.msi`、`SHA256SUMS.txt`。SHA-256 分别为 `d9d204be0723a5a403676926e7d2b35f9cb348cee0a0911a5f7bdf453fe76ccf`、`a21e340f449a09e991364cd7ba1723fe639b1cc0678574c314d41457e2c3af03`；下载资产按校验和文件复核通过。
- 两个 Windows 产物均为 `NotSigned`；README 与 Release 说明已如实标注，并要求核对 `SHA256SUMS.txt`。
- 发布后确认 GitHub 会把资产名中的空格替换为点；`SHA256SUMS.txt` 的内容和 Release 说明中的 MSI 链接已修正为实际资产名，已发布标签未移动。
- 剩余风险已记录在 [已知实现差异与待确认事项](../../design/technical/known-constraints.md)：安装包未签名、更新仅手动检查且不自动安装、启动时不自动检查，以及前端类型检查缺口和构建依赖审计告警。
