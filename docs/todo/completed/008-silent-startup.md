# 008 增加静默启动与手动启动直接显示主界面设置

目标：设置页增加静默启动选项。开启后，开机自启仅常驻托盘；手动启动默认也仅显示托盘图标，并可通过设置允许手动启动时直接打开主界面。

授权依据：用户于 2026-12-26 提出本功能需求；未授权 Git 提交、推送或正式发布。

起始状态：`main` 位于 `9f977cf`，工作区干净；已发布 v0.2.4；无相关进行中 todo。

规则与适用专项：AI Coding Rules v2.5；第 0～8 节、第 11 节（Tauri 构建与接口）适用；按桌面前端交互核对第 9 节。工作语言为简体中文，不改动项目属性与发布状态。

影响分析：
- `STARTUP_001`：启动初始显示改由后端按「启动来源 + 静默设置」判定，前端完成设置加载后再决定是否调用 `show_main_window`。
- `SETTINGS_001`、`SETTINGS_002`：设置模型新增静默启动、手动启动直接显示主界面两个布尔字段；旧设置缺省兼容；保存时同步开机自启注册。
- 开机自启：注册命令使用 `--autostart` 参数区分开机启动与用户手动启动；静默启动开启时确保注册开机自启。
- 不变链路：托盘左键、托盘菜单、全局快捷键仍可随时显示主窗口；关闭/退出、窗口位置和原有非静默启动行为保持。
- 同步地图：`docs/code-map/INDEX.md`、`src/INDEX.md`、`src/frontend/{components,services,types}/INDEX.md`、`src/styles/INDEX.md`、`src-tauri/INDEX.md`、`src-tauri/src/{INDEX.md,commands/INDEX.md,config/INDEX.md}`；功能地图 `docs/flow-map/{INDEX.md,window/INDEX.md,settings/INDEX.md}`；设计与 `README.md`。

验收：
- 静默启动关闭：手动启动直接显示主窗口；仅开启开机自启时，开机启动仍按现有行为显示主窗口。
- 静默启动开启：开机自启注册生效；带 `--autostart` 的启动无论「手动启动直接显示」是否开启都只驻留托盘。
- 静默启动开启且「手动启动时直接打开主界面」关闭：手动启动只驻留托盘。
- 静默启动开启且「手动启动时直接打开主界面」开启：手动启动直接显示主窗口；开机启动仍只驻留托盘。
- 旧设置文件无新字段时可正常读取并使用默认值；设置保存后新字段持久化，重启后生效。
- 托盘左键、全局快捷键与托盘「设置」仍能显示主窗口；非静默模式的原有行为不回归。
- 前端构建、Rust 测试通过；相关设计、地图、索引、README 同步，任务归档。

- [x] 建立功能与技术设计并分析启动/设置/自启链路
- [x] 实现设置字段、旧设置兼容与后端启动可见性判定
- [x] 实现开机自启参数与设置保存同步
- [x] 实现设置页静默启动及手动启动直接显示界面
- [x] 补充并运行 Rust 测试与前端构建
- [x] 同步设计、代码地图、功能地图与 README
- [x] 验收、勾选并归档任务

实现与验证记录（2026-12-26）：

- 设置：新增 `silentStartup`（默认 `false`）和 `showMainWindowOnManualLaunch`（默认 `false`），`settingsVersion` 归一化为 3；旧设置缺少新字段时使用默认值。静默启动开启时读取、保存均归一化为 `launchAtStartup = true`；关闭静默启动不会自动取消已开启的开机自启动（已在 README 与产品设计注明）。
- 启动：开机自启注册命令附加 `--autostart`；`startup.rs` 识别启动来源并计算可见性；`should_show_main_window_on_startup` 只读返回结果；`AppStartup` 仅在返回 `true` 时调用 `show_main_window`，查询失败回退显示。静默启动开启时，开机启动始终隐藏，手动启动由「手动启动时直接打开主界面」控制。
- 界面：`WindowSettings.svelte` 增加静默启动、手动启动直接显示主界面及说明；勾选静默启动会同步勾选并禁用开机自启动；`settings.css` 仅增加设置页说明与缩进样式，未改公共基础样式或布局。
- 验证：`npm.cmd run build` 通过（178 个模块）；`cargo test --manifest-path src-tauri\Cargo.toml` 通过（17 个测试，含新增的 5 个启动来源/可见性测试和 2 个旧设置/归一化测试）；Vite 预览 + 无头 Edge CDP 实测设置页初始禁用、静默启动与开机自启动联动、手动直接显示启用/禁用、保存反馈「设置已保存」和面板内部滚动，截图检查无布局错位。
- 文档检查：脚本检查 50 个 Markdown 文件无失效本地链接、代码地图记录路径均存在；`git diff --check` 通过。全仓 `cargo fmt --check` 仍报告 4 个无关既有文件的格式差异；本次修改的 Rust 文件已单独格式化，未改动这些无关文件。
- 地图与设计：已同步 `src-tauri/src/{INDEX.md,commands/INDEX.md,config/INDEX.md}`、`src/frontend/{components,services,types}/INDEX.md`、`src/styles/INDEX.md`、`docs/flow-map/{INDEX.md,window/INDEX.md,settings/INDEX.md}`、架构/数据接口/已知约束/产品设计和 README；`docs/code-map/INDEX.md`、`src/INDEX.md`、`src/frontend/INDEX.md`、`src-tauri/INDEX.md` 核对后无需改动。
- 未验证与剩余风险：当前环境未执行真实 Windows 注销/重启登录，也未写入 HKCU Run 启动项；实际开机后的托盘常驻与自动自启注册建议在真实桌面会话中复核。参数识别和可见性规则已由单元测试覆盖。
- Git：未提交、推送或发布（本次未获得相应授权）。
- 后续：用户于同日授权任务 009，已完成本地 CI、提交、推送与 v0.3.0 GitHub Release；详见 [009-release-v0.3.0.md](009-release-v0.3.0.md)。
