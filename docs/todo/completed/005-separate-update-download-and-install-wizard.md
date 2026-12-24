# 005 更新下载与安装分步并启用安装向导

目标：设置页检查到新版本后先显示「下载更新」，下载完成按钮变成「安装」；点击安装后由 Tauri 退出应用并打开 NSIS 安装向导，用户逐步选择安装目录，完成页默认勾选启动新版本。

授权依据：用户于 2026-12-25 要求调整设置页更新流程；随后在发布确认中选择「提交、推送并发布 v0.2.2（推荐）」，授权范围包含本地 CI、标签和 GitHub Release。

起始状态：`main` 位于 `4e4f3e6`，已发布 v0.2.1；工作区干净。

影响分析：
- `UPDATE_001`：`downloadAndInstall` 拆分为 `download` 与 `install` 两步，界面增加下载完成状态和安装按钮；检查、下载来源和签名校验不变。
- `tauri.conf.json` 的 Windows 更新安装模式由 `passive` 改为 `basicUi`；NSIS 向导页面（包括目录选择与完成页）恢复，`/P` 与 `/R` 不再传入，完成页的启动勾选项默认选中。
- 无 Rust 命令、数据接口、用户数据、SEO 或业务功能变更；托盘与窗口布局修复保持不变。
- 同步代码地图（components、services、src-tauri）、功能地图 `UPDATE_001`、产品/技术设计、README 与发布说明。

验收：
- 检查到新版本后显示「下载更新」；点击后显示下载进度，下载签名校验通过且完成后同一按钮变为「安装」。
- 下载完成后不自动安装；点击「安装」时应用退出并出现 NSIS 安装向导，可进入目录选择与安装页面；完成页提供默认勾选的启动选项。
- 下载失败、安装未启动时显示可读错误，保留现有应用与用户数据。
- 前端构建、Rust 测试、打包/发布流程通过；相关文档与地图同步。

- [x] 核对 Tauri Updater 的下载、安装、BasicUi 与 NSIS 向导行为
- [x] 拆分更新服务与设置页状态
- [x] 将 Windows 安装模式改为 basicUi
- [x] 同步设计、代码地图、功能地图与 README
- [x] 运行构建、测试与可用性检查
- [x] 提交、推送并发布 v0.2.2
- [x] 归档任务并汇报

实现记录：

- `downloadAppUpdate` 调用官方 `Update.download`，`installAppUpdate` 单独调用 `Update.install`；`UpdateSettings` 用 `downloading/downloaded/installing` 区分状态，下载完成后显示「安装」。
- Windows 更新安装模式设为 `basicUi`。Tauri Updater 2.6.0 的 `BasicUi` 不传 `/P` 或 `/R`，只追加 `/UPDATE`、`/ARGS`；NSIS 模板因此保留欢迎、目录选择、安装和完成页，完成页的 `MUI_FINISHPAGE_RUN` 默认勾选并启动新版本。`Update.install` 在 Windows 启动安装器后退出当前应用（插件源码中的 `std::process::exit(0)`）。
- 本地已通过 `npm run build`（177 个模块）和 `npx tsc --noEmit`（退出码 0）。尚未实机点击安装向导；发布后需要在已安装 v0.2.1 的桌面环境中确认：检查更新 → 下载 → 按钮变「安装」→ 应用退出并出现向导 → 目录选择 → 安装 → 完成页默认启动。
- 发布与核验（2026-12-24 UTC）：发布提交 `222c64f16cc1e8ffa66182aa25a884ddcd7da897` 已推送，标签 `v0.2.2`（标签对象 `e41d7db6916dcd1d12b73926e141fa7bf36846ea`）指向该提交。GitHub Release 为 [v0.2.2](https://github.com/TaoJinGe/Windows-Translator/releases/tag/v0.2.2)，非草稿、非预发布且为 Latest；本地 CI 通过 `npm ci`、Vite 构建、Rust 10 个测试、NSIS 打包和更新签名（本机磁盘有限，沿用 `CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_PROFILE_TEST_DEBUG=0`、`CARGO_INCREMENTAL=0`）。
- 实际资产：`windows-translator-setup-0.2.2-x64.exe` 3,467,688 字节，SHA-256 `11231b9e7555bf660fcd3e224207c10cc413e188e757e8eee8fce002d3d73855`；`.sig` 432 字节，SHA-256 `ff2b5efda568c288000efbc9ac3dba200e01f1f05a72a0038acd13919cd6e5c3`；`latest.json` 4,051 字节，SHA-256 `d4f6c708488f7ad7a2f69c0c5ee2fa944185eca523f1df73c44e33a52f1404a7`；`SHA256SUMS.txt` 295 字节，SHA-256 `eb53a4afc95105c8cadc2dbedf2a63ca348f113561baa6c428ecd5e945561318`。
- 远端重新下载并按 `SHA256SUMS.txt` 核对通过；最新更新入口返回 `version=0.2.2`，`notes` 为字符串，清单中的签名与实际 `.sig` 一致，URL 指向 0.2.2 安装包。安装程序的 Windows 签名状态为 `NotSigned`。`main` 随后补记本任务归档。
- 剩余风险：NSIS 向导的完整点击流程（下载→按钮变安装→应用退出→向导目录选择→安装→完成页启动）尚未在真实桌面上手工验收；发布后需要在已安装 v0.2.1 的机器上确认。`npm audit` 仍报告 4 high、1 critical（前端构建工具链），本次未升级。Windows 安装程序仍未配置 Authenticode 代码签名。
