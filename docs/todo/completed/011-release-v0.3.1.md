# 011 发布 v0.3.1 手动启动设置与安装顺序修正

目标：完成本地 CI，提交并推送任务 010 的修复，发布 GitHub Releases `v0.3.1`，上传 Windows NSIS 安装程序、更新签名、`latest.json` 与 `SHA256SUMS.txt`，并完成远端核验与归档。

授权依据：用户于 2026-12-26 明确要求「本地完成ci，并推送GitHub Releases」。授权范围包含：提交任务 010 的修复与本次发布准备、正常推送 `origin/main`、创建并推送 `v0.3.1` 标签（若本地无同名标签）、创建 GitHub Release 并上传发布资产。未授权长期授权、强推、改写历史、修改可见性或发布后续版本。

起始状态：`main` 位于 `6015d23`，与 `origin/main` 同步；任务 010 的修复尚未提交，最新已发布稳定版本为 `v0.3.0`，远端无 `v0.3.1` 标签或 Release。

版本依据：本次是兼容的 Bug 修复（独立化手动启动直接显示设置；安装向导先出现、开始安装前才关闭应用），按 SemVer 递增补丁版本 `0.3.0 → 0.3.1`，标签 `v0.3.1`。更新 `package.json`、`package-lock.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock` 和 `src-tauri/tauri.conf.json`。

影响分析：
- 发布说明新增 `docs/releases/v0.3.1.md`，列出手动启动设置独立化、更新安装顺序修复，以及下载、安装、更新与安全说明，直接链接本次资产。
- 代码地图总入口增加 v0.3.1 发布说明链接；任务 010 的代码、地图与设计已在功能提交中。
- 发布成功后再更新项目属性的已发布版本、产品范围、软件更新/安装器设计与更新功能状态，并记录 010/011 验证证据。
- 不修改更新端点、公钥、安装模式、NSIS 默认目录或其他业务行为；不提交构建产物和密钥。

验收：
- 本地 CI（`scripts/ci.ps1`，由发布脚本在发布提交上执行）通过：`npm ci`、前端构建、Rust 19 个测试、NSIS 安装版打包与更新签名。
- 修复提交和发布提交已正常推送到 `origin/main`；标签 `v0.3.1` 指向发布提交；GitHub Release 为最新、非草稿、非预发布。
- 发布资产包含 `windows-translator-setup-0.3.1-x64.exe`、同名 `.sig`、`latest.json`、`SHA256SUMS.txt`；重新下载并按校验和核对通过。
- `latest.json` 的版本、URL、签名与 `.sig` 一致；安装程序 Windows 签名状态如实记录（预计 `NotSigned`）。
- 同步发布状态与归档 todo；最终工作区干净，远端核验结果与实际一致。

- [x] 建立发布任务并核对远端版本、提交与分支状态
- [x] 更新版本号并准备 v0.3.1 发布说明与发布相关文档
- [x] 提交并推送任务 010 修复与发布准备变更
- [x] 运行本地 CI（发布脚本）并发布 GitHub Releases v0.3.1
- [x] 下载并校验发布资产、更新清单、标签和最新 Release 状态
- [x] 更新发布状态、归档任务并推送归档提交
- [x] 最终核对工作区、远端提交、标签、Release 与附件哈希

实现与验证记录（2026-12-26）：

- 提交：修复提交 `e34c22a821e6750223fe083a31bf0a6a87b6bb66`（`fix: 独立化手动启动设置并修正更新安装顺序`）；发布提交 `caf36e7e7589c931552e27e33efc03bd2a1fb2a7`（`chore: 准备 v0.3.1 发布`）。`package.json`、`package-lock.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json` 版本统一为 `0.3.1`。
- 本地 CI：`scripts/release.ps1` 在发布提交上执行 `scripts/ci.ps1` 并通过：`npm ci`、Vite 构建（178 个模块）、Rust 19 个测试、NSIS 安装版打包与更新签名。`npm audit` 报告 5 个漏洞（4 high、1 critical，均为前端构建工具依赖，本次未升级）。
- GitHub Release：[v0.3.1](https://github.com/TaoJinGe/Windows-Translator/releases/tag/v0.3.1)，发布时间 2026-12-26T03:17:03Z，非草稿、非预发布；`releases/latest` 返回 `v0.3.1`；Release 正文与 `docs/releases/v0.3.1.md` 一致。
- 标签：`v0.3.1` 标签对象 `462865e654628f6f544cb3092215bfd79e64cfd5`，指向发布提交 `caf36e7e7589c931552e27e33efc03bd2a1fb2a7`；远端与本地一致。修复提交与发布提交已推送到 `origin/main`，归档提交随后推送且不移动标签。
- 发布资产已重新下载并按 `SHA256SUMS.txt` 核对，远端 digest 与本地哈希一致：
  - `windows-translator-setup-0.3.1-x64.exe`：3,484,742 字节，SHA-256 `b47462725b8729dd3d553e0c6c0293c00054154c882d8c943167879374ea81a5`
  - `windows-translator-setup-0.3.1-x64.exe.sig`：432 字节，SHA-256 `96188f3b7db2644eb6aa23e6b8c458ea8fb959dda048e1367a47c7c09cb0d9c8`
  - `latest.json`：3,828 字节，SHA-256 `962197e03eee93bc5f62bbb3286f35b46f9f2823bb173921999e8ad3d1664463`
  - `SHA256SUMS.txt`：295 字节，SHA-256 `b4b434bda19f067ae60097ccdd43546ca9b74b986dfbdd22d8f2363ef51f0d3a`
- `latest.json` 的 `version=0.3.1`、`notes` 为字符串且与发布说明逐字一致、URL 指向 `v0.3.1` 安装包、签名与 `.sig` 一致；`releases/latest/download/latest.json` 下载内容与资产文件逐字节一致。
- Windows Authenticode 状态：`NotSigned`（未配置 Windows 代码签名）；Tauri 更新签名已生成并上传。
- 剩余风险：真实 Windows 重启后的开机自启/托盘仍需实机复核；真实安装环境中的 UAC、向导逐页继续、开始安装前关闭应用和取消向导流程尚未人工点击验收；`npm audit` 的既有 5 个前端构建依赖漏洞未处理。
