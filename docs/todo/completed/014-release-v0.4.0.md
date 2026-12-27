# 014 发布 v0.4.0 窗口大小记忆与自启动切换修复

目标：提交并推送任务 012/013 的已验证改动，运行本地 CI，发布 GitHub Releases `v0.4.0`，上传 Windows NSIS 安装程序、更新签名、`latest.json` 与 `SHA256SUMS.txt`，并完成远端核验与归档。

授权依据：用户于 2026-12-28 明确要求「自动本地CI，然后提交发布GitHub release」。授权范围包含：提交任务 012/013 的修复与功能、本次发布准备、正常推送 `origin/main`、创建并推送 `v0.4.0` 标签（若本地无同名标签）、创建 GitHub Release 并上传发布资产。未授权长期授权、强推、改写历史、修改可见性或发布后续版本。

起始状态：`main` 位于 `079a715`，与 `origin/main` 同步；工作区保留任务 012（静默启动时可取消开机自启动）与任务 013（记住上次窗口大小）尚未提交的改动；最新已发布稳定版本为 `v0.3.1`，远端无 `v0.4.0` 标签或 Release。

版本依据：本次包含兼容的用户可见新功能（记住上次窗口大小）及兼容缺陷修复（开机自启动可独立取消），按 SemVer 将次版本号从 `0.3.1` 递增为 `0.4.0`（Z 归零），标签 `v0.4.0`。更新 `package.json`、`package-lock.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock` 和 `src-tauri/tauri.conf.json`。

影响分析：
- 发布说明新增 `docs/releases/v0.4.0.md`，包含窗口大小记忆、开机自启动取消修复，以及下载、安装、更新与安全说明，并直接链接本次资产。
- 代码地图总入口增加 v0.4.0 发布说明链接；任务 012/013 的代码、地图与设计已在功能提交中。
- 发布成功后更新项目属性的已发布版本、产品范围、窗口/设置设计状态、窗口功能地图状态以及任务 012/013 的发布后续记录。
- 不修改更新端点、公钥、安装模式、NSIS 默认目录或其他业务行为；不提交构建产物和密钥。

验收：
- 本地 CI（`scripts/ci.ps1`，由发布脚本在发布提交上执行）通过：`npm ci`、前端构建、Rust 21 个测试、NSIS 安装版打包与更新签名。
- 任务 012/013 功能提交和发布提交已正常推送到 `origin/main`；标签 `v0.4.0` 指向发布提交；GitHub Release 为最新、非草稿、非预发布。
- 发布资产包含 `windows-translator-setup-0.4.0-x64.exe`、同名 `.sig`、`latest.json`、`SHA256SUMS.txt`；重新下载并按校验和核对通过。
- `latest.json` 的版本、URL、签名与 `.sig` 一致；安装程序 Windows 签名状态如实记录（预计 `NotSigned`）。
- 同步发布状态与归档 todo；最终工作区干净，远端核验结果与实际一致。

- [x] 建立发布任务并核对远端版本、提交与分支状态
- [x] 更新版本号并准备 v0.4.0 发布说明与发布相关文档
- [x] 提交并推送任务 012/013 改动与发布准备变更
- [x] 运行本地 CI（发布脚本）并发布 GitHub Releases v0.4.0
- [x] 下载并校验发布资产、更新清单、标签和最新 Release 状态
- [x] 更新发布状态、归档任务并推送归档提交
- [x] 最终核对工作区、远端提交、标签、Release 与附件哈希

实现与验证记录（2026-12-28）：

- 提交：功能与修复提交 `29374a37f2507c75c61097262f365b451bd00802`（`feat: 记住窗口大小并修复开机自启动取消`）；发布提交 `737b3984473afe21d3e95a82a15e29df58991e7f`（`chore: 准备 v0.4.0 发布`）。`package.json`、`package-lock.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json` 版本统一为 `0.4.0`。
- 本地 CI：`scripts/release.ps1` 在发布提交上执行 `scripts/ci.ps1` 并通过：`npm ci`、Vite 构建（178 个模块）、Rust 21 个测试、NSIS 安装版打包与更新签名。`npm audit` 报告 5 个漏洞（4 high、1 critical，均为前端构建工具依赖，本次未升级）。
- GitHub Release：[v0.4.0](https://github.com/TaoJinGe/Windows-Translator/releases/tag/v0.4.0)，发布时间 2026-12-27T16:46:47Z，非草稿、非预发布；`releases/latest` 返回 `v0.4.0`；Release 正文与 `docs/releases/v0.4.0.md` 一致。
- 标签：`v0.4.0` 标签对象 `cf08bcc1be35fa592fffa55c755c670b36066efd`，指向发布提交 `737b3984473afe21d3e95a82a15e29df58991e7f`；远端与本地一致。功能提交与发布提交已推送到 `origin/main`，归档提交随后推送且不移动标签。
- 发布资产已重新下载并按 `SHA256SUMS.txt` 核对，远端 digest 与本地哈希一致：
  - `windows-translator-setup-0.4.0-x64.exe`：3,494,071 字节，SHA-256 `ef03c81267a1ed3938beb723f7d7e345ab97168d2eb889776d1b36ef7d60ed87`
  - `windows-translator-setup-0.4.0-x64.exe.sig`：432 字节，SHA-256 `75d53db8d8a804979f0b4d62d8fe826a3da55c73e8cf5cd3038d5e4bca99f520`
  - `latest.json`：4,090 字节，SHA-256 `542ac2995f9be813468829afe59b63d5017297db8a25c926758253943eaff8b2`
  - `SHA256SUMS.txt`：295 字节，SHA-256 `2968340a216c68b6b94abfe344fbf88332fd2cb97785ce289d4a33b9610c66fa`
- `latest.json` 的 `version=0.4.0`、`notes` 为字符串且与发布说明逐字一致、URL 指向 `v0.4.0` 安装包、签名与 `.sig` 一致；`releases/latest/download/latest.json` 下载内容与资产文件逐字节一致。
- Windows Authenticode 状态：`NotSigned`（未配置 Windows 代码签名）；Tauri 更新签名已生成并上传。
- 剩余风险：真实 Windows 桌面上的拖动窗口尺寸后重启/关机恢复、开机自启注册与取消、不同 DPI/多显示器恢复尚未人工点击验收；安装程序未配置 Windows 代码签名；`npm audit` 的既有 5 个前端构建依赖漏洞未处理。
