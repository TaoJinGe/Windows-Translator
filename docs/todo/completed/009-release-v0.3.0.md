# 009 发布 v0.3.0 静默启动

目标：完成静默启动功能的本地 CI，提交并推送 main，发布 GitHub Releases `v0.3.0`，上传 Windows NSIS 安装程序、更新签名、`latest.json` 与 `SHA256SUMS.txt`，并完成远端核验与归档。

授权依据：用户于 2026-12-26 明确要求「本地完成ci，并推送GitHub Releases」。本次授权范围包含：提交本次任务变更、正常推送 `origin/main`、创建并推送 `v0.3.0` 标签（若本地无同名标签）、创建 GitHub Release 并上传发布资产。未授权长期授权、强推、改写历史、修改可见性或发布后续版本。

起始状态：`main` 位于 `9f977cf`，与 `origin/main` 同步，工作区包含任务 008 尚未提交的静默启动实现及归档记录；最新已发布稳定版本为 `v0.2.4`，远端无 `v0.3.0` 标签或 Release。

版本依据：本次是兼容的用户可见新功能，按 SemVer 将次版本号从 `0.2.4` 递增为 `0.3.0`（Z 归零），标签 `v0.3.0`。更新 `package.json`、`package-lock.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock` 和 `src-tauri/tauri.conf.json`。

影响分析：
- 发布说明新增 `docs/releases/v0.3.0.md`，包含新增、下载、安装、更新与安全说明，并直接链接本次资产。
- 代码地图总入口增加 v0.3.0 发布说明链接；任务 008 的代码、功能地图与设计已在提交范围内。
- 发布成功后再更新项目属性的已发布版本、产品范围、软件更新设计与更新功能状态，并记录 008/009 验证证据。
- 不修改更新端点、公钥、安装模式、NSIS 模板或其他业务行为；不提交构建产物和密钥。

验收：
- 本地 CI（`scripts/ci.ps1`，由发布脚本在发布提交上执行）通过：`npm ci`、前端构建、Rust 测试、NSIS 安装版打包与更新签名。
- 发布提交已正常推送到 `origin/main`；标签 `v0.3.0` 指向该提交；GitHub Release 为最新、非草稿、非预发布。
- 发布资产包含 `windows-translator-setup-0.3.0-x64.exe`、同名 `.sig`、`latest.json`、`SHA256SUMS.txt`；重新下载并按校验和核对通过。
- `latest.json` 的版本、URL、签名与 `.sig` 一致；安装程序 Windows 签名状态如实记录（预计 `NotSigned`）。
- 同步发布状态与归档 todo；最终工作区干净，远端核验结果与实际一致。

- [x] 建立发布任务并核对远端版本、提交与分支状态
- [x] 更新版本号并准备 v0.3.0 发布说明与发布相关文档
- [x] 提交并推送静默启动功能与发布准备变更
- [x] 运行本地 CI（发布脚本）并发布 GitHub Releases v0.3.0
- [x] 下载并校验发布资产、更新清单、标签和最新 Release 状态
- [x] 更新发布状态、归档任务并推送归档提交
- [x] 最终核对工作区、远端提交、标签、Release 与附件哈希

实现与验证记录（2026-12-26）：

- 提交：功能提交 `f488152ba47efa424b1b59225cbf54fb737ffdf5`（`feat: 增加静默启动与手动启动直接显示设置`）；发布提交 `fa12555e0177f3ba49f6b505d413f262f4019125`（`chore: 准备 v0.3.0 发布`）。`package.json`、`package-lock.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json` 版本统一为 `0.3.0`。
- 本地 CI：`scripts/release.ps1` 在发布提交上执行 `scripts/ci.ps1` 并通过：`npm ci`、Vite 构建（178 个模块）、Rust 17 个测试、NSIS 安装版打包与更新签名。`npm audit` 报告 5 个漏洞（4 high、1 critical，均为前端构建工具依赖，本次未升级）。
- GitHub Release：[v0.3.0](https://github.com/TaoJinGe/Windows-Translator/releases/tag/v0.3.0)，发布时间 2026-12-26T02:29:28Z，非草稿、非预发布；`releases/latest` 返回 `v0.3.0`；Release 正文与 `docs/releases/v0.3.0.md` 一致。
- 标签：`v0.3.0` 标签对象 `28e59d9d3d1f7595293e192f65b00a2b435a5f9a`，指向发布提交 `fa12555e0177f3ba49f6b505d413f262f4019125`；远端与本地一致。发布提交已推送到 `origin/main`，归档提交随后推送且不移动标签。
- 发布资产已重新下载并按 `SHA256SUMS.txt` 核对，远端 digest 与本地哈希一致：
  - `windows-translator-setup-0.3.0-x64.exe`：3,473,578 字节，SHA-256 `5a71e6d09b524fdfcc6b8799ec44550ea4a4cca515c7cafa1c6eeb4c32c27bb5`
  - `windows-translator-setup-0.3.0-x64.exe.sig`：432 字节，SHA-256 `2e3da23fd3d1acf94e9a31147e41edfa14f22a2eac78dff75ee4a0b4daf8c0ed`
  - `latest.json`：4,024 字节，SHA-256 `8af2d1fe2a405bd473932aa8f499c77c6f7a14a3dc76b2f312e0f7288b5af906`
  - `SHA256SUMS.txt`：295 字节，SHA-256 `9e07c8d6f482e6bd5b36b309baee0c1b45acad2f43f3e71bf8f713887b785018`
- `latest.json` 的 `version=0.3.0`、`notes` 为字符串且与发布说明一致、URL 指向 `v0.3.0` 安装包、签名与 `.sig` 一致；`releases/latest/download/latest.json` 下载内容与资产文件逐字节一致。
- Windows Authenticode 状态：`NotSigned`（未配置 Windows 代码签名）；Tauri 更新签名已生成并上传。
- 剩余风险：真实 Windows 重启/登录后的开机自启、托盘常驻与手动启动显示仍需实机人工验证；跨版本实机覆盖安装升级和安装向导交互未在本次人工点击验收；`npm audit` 的既有 5 个前端构建依赖漏洞未处理。
