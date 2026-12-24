# 004 修复托盘左键唤出与主窗口缩放布局

目标：修复托盘图标左键点击无法显示或置前已打开的主窗口，以及放大外层窗口时翻译页两个文本域不跟随伸缩的问题。

授权依据：用户于 2026-12-24 报告这两个问题并要求修复；随后在发布确认中明确授权提交、推送并发布 v0.2.1（包含本地 CI、标签和 GitHub Release）。

起始状态：`main` 位于 `a89406a`，已发布 v0.2.0；工作区干净。

影响分析：
- `WINDOW_003`：托盘左键目前调用切换逻辑；改为始终显示并置前，菜单「显示/隐藏」仍保留切换。
- `WINDOW_001`、`WINDOW_004`：`window_control::show` 增加恢复最小化，影响前端显示命令、托盘设置入口等显示路径。
- 翻译页布局：移除文本域内部拖拽缩放，应用外壳与两个文本域改为随主窗口伸缩；无接口、数据或新增 FLOW_ID。
- 同步代码地图（tray、window、components、styles）、功能地图（window、translation）、产品与技术设计。

验收：
- 托盘左键在窗口隐藏、最小化、被其他窗口遮挡时均能显示并置前；窗口已经显示时再次点击不会隐藏或重复创建窗口。
- 拖动主窗口边框时，固定边距和操作栏保持不变，原文框与结果框同时扩展/收缩；两个文本域不再显示内部拖拽缩放手柄。
- 设置页和历史页在较小窗口中仍可内部滚动；前端构建、Rust 测试通过。
- 文档与地图同步，任务归档，明确未验证项及提交/发布状态。

- [x] 定位托盘、窗口与布局代码并分析影响
- [x] 修复托盘左键唤出与最小化恢复
- [x] 修复翻译页响应式布局并关闭文本域手动缩放
- [x] 同步设计、代码地图和功能地图
- [x] 运行构建、测试与布局验证
- [x] 归档任务并汇报

实现与验证记录（2026-12-24）：

- 托盘：左键图标事件从调用切换改为 `show_window`（始终显示）；窗口控制的 `show` 在 `window.show()` 前恢复最小化。依据 Tauri 2.11.2 与 tao 0.35.3 的 Windows 实现，`show` 只设置可见，`set_focus` 在窗口最小化时不会激活窗口，因此最小化窗口必须显式恢复。托盘菜单「显示/隐藏」保持切换行为。
- 布局：应用外壳占满视口；翻译页两个文本域改为 `flex: 1 1 0`、`min-height: 0`、`resize: none`。在 Edge 无头窗口用 CDP 实测：520×480 时应用外壳 520×480、文本域各宽 492 高 156；900×700 时应用外壳 900×700、文本域各宽 872 高 266，两者 `resize` 均为 `none`、`flexBasis` 均为 `0px`。
- 设置页在 900×700 视口下 `clientHeight=628`、`scrollHeight=1035`、`overflowY=auto`，正文高度保持 700；历史页也可内部滚动。
- 前端 `npm run build` 成功（177 个模块）；Rust `cargo test --manifest-path src-tauri/Cargo.toml` 10 个测试通过。
- 本环境 `cua.getCapabilities()` 的 `systemInput` 为 `false`，无法通过系统托盘鼠标点击做人工交互验证；托盘行为已通过代码路径、Tauri/tao 实现核对和编译测试确认，实际托盘左键体验仍需在 Windows 桌面上手动复验。
- 发布与核验（2026-12-24 UTC）：代码与版本提交 `551390c`，随后补交响应式样式的提交 `e7ce990` 已推送；标签 `v0.2.1`（标签对象 `e7b37f17dd1591b09701a537d52c21648a8ddcab`）指向 `e7ce990b608eaca980e78fe471de4c800f0475cf`，发布时远端 `main` 为该提交。
- GitHub Release：[v0.2.1](https://github.com/TaoJinGe/Windows-Translator/releases/tag/v0.2.1)，非草稿、非预发布且为 Latest。本地 CI 在发布提交上通过：`npm ci`、Vite 构建、Rust 10 个测试、NSIS 打包与更新签名。本机磁盘余量有限，发布 CI 设置了 `CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_PROFILE_TEST_DEBUG=0`、`CARGO_INCREMENTAL=0`；测试代码与测试项未改。安装程序 Windows 签名状态为 `NotSigned`。
- 实际资产：`windows-translator-setup-0.2.1-x64.exe` 3,469,795 字节，SHA-256 `8946bb761baff202535b817b4e040421c7499c4352c91856204a60dd5358304b`；`.sig` 432 字节，SHA-256 `409b514de15b35c231b257815d2e8dd69b0afd6b1ff30bb76b3d7d9a17fbcb69`；`latest.json` 3,973 字节，SHA-256 `4b8ec1c1af88d080d389cad0c5b1ba9e9f1dfc4a6238accb51cb3be40e00956e`；`SHA256SUMS.txt` 295 字节，SHA-256 `0a60e2f55e4143d6d893e51f5d4d863c205a8c3cc51e811629fbfec3e5db800b`。
- 远端重新下载资产并按 `SHA256SUMS.txt` 核对通过；`releases/latest/download/latest.json` 返回 `version=0.2.1`，`notes` 为字符串，清单签名与实际 `.sig` 一致，URL 指向 0.2.1 安装包。2026-12-24 的 `npm audit` 报告 5 个漏洞（4 high、1 critical，均为前端构建工具依赖）；未在本次修复范围内升级。
- 剩余风险：托盘左键与最小化恢复尚未在真实 Windows 系统托盘中手动点击验收（本环境 `systemInput=false`）；实际从已安装 v0.2.0 点击更新到 v0.2.1 的完整升级流程也未实机点击验收，已核对远端更新清单、签名和最新版本入口。布局已用无头 Edge/CDP 在 520×480 和 900×700 下测量验证。Windows 安装程序仍未配置 Authenticode 代码签名。
