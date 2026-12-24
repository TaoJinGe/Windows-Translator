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
- [ ] 运行构建、测试与可用性检查
- [ ] 提交、推送并发布 v0.2.2
- [ ] 归档任务并汇报

实现记录：

- `downloadAppUpdate` 调用官方 `Update.download`，`installAppUpdate` 单独调用 `Update.install`；`UpdateSettings` 用 `downloading/downloaded/installing` 区分状态，下载完成后显示「安装」。
- Windows 更新安装模式设为 `basicUi`。Tauri Updater 2.6.0 的 `BasicUi` 不传 `/P` 或 `/R`，只追加 `/UPDATE`、`/ARGS`；NSIS 模板因此保留欢迎、目录选择、安装和完成页，完成页的 `MUI_FINISHPAGE_RUN` 默认勾选并启动新版本。`Update.install` 在 Windows 启动安装器后退出当前应用（插件源码中的 `std::process::exit(0)`）。
- 本地已通过 `npm run build`（177 个模块）和 `npx tsc --noEmit`（退出码 0）。尚未实机点击安装向导；发布后需要在已安装 v0.2.1 的桌面环境中确认：检查更新 → 下载 → 按钮变「安装」→ 应用退出并出现向导 → 目录选择 → 安装 → 完成页默认启动。
