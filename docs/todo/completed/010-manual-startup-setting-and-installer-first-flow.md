# 010 手动启动直接显示设置独立化与安装流程顺序修正

目标：把「手动启动时直接打开主界面」从静默启动的禁用子项改为始终可编辑的独立设置；更新流程改为点击「安装」先打开 NSIS 安装向导，用户逐页继续，到开始安装前才自动关闭正在运行的应用并继续安装。

授权依据：用户于 2026-12-26 报告两个问题并要求修正：关闭静默启动时无法勾选手动启动直接显示；点击安装后应用过早退出，要求先显示安装向导、到安装前再退出。本次未授权 Git 提交、推送或正式发布。

起始状态：`main` 位于 `6015d23`，与 `origin/main` 同步，工作区干净；最新已发布版本为 `v0.3.0`；无进行中 todo。

影响分析：
- `SETTINGS_002`：`WindowSettings.svelte` 移除手动启动直接显示复选框的 `disabled` 与缩进子项样式，更新提示文案；该布尔值本来就独立持久化，无需修改设置格式。
- `UPDATE_001`：不再调用官方 updater 的 `install()`（其内部启动安装程序后立即 `process::exit(0)`）。改为通过公开 updater API 下载并校验更新字节、写入受控临时文件；点击安装时只启动带 `/UPDATE` 的 NSIS 向导，不退出应用。
- `UPDATE_001`：新增更新安装准备/启动/清理 Tauri 命令与应用内暂存状态；保留官方 updater 的检查、版本比较和更新包签名校验，不改变更新源、公钥或安装模式。
- NSIS 更新模式在 `Section Install` 开头自动关闭正在运行的主程序，然后继续安装；非更新安装仍保留原有的运行中检测交互。
- 同步 `docs/code-map`、`docs/flow-map`、架构/数据接口/安装器/软件更新/已知约束/产品设计与 README；不新增 FLOW_ID。

验收：
- 静默启动关闭或开启时，「手动启动时直接打开主界面」复选框始终可勾选、取消并保存；开启静默启动且未勾选时手动启动仅显示托盘，勾选后手动启动直接显示主窗口；开机启动仍仅显示托盘。
- 点击「安装」后应用保持运行，先出现 NSIS 向导；用户继续向导，到安装开始前才自动关闭 `windows-translator.exe` 并继续安装。
- 用户取消向导时应用仍保持运行；失败时前端显示可读错误，不把启动安装程序等同于安装成功。
- 更新下载仍经过 Tauri 更新签名校验；`latest.json` 的版本、URL、签名和 Windows `/UPDATE` 流程保持兼容。
- 前端构建、Rust 测试和 NSIS 模板编译/打包通过；未实机验证的安装流程如实记录。

- [x] 建立任务、核对相关代码与设计并完成影响分析
- [x] 独立化手动启动直接显示设置并同步提示/样式
- [x] 实现更新安装程序暂存、启动与清理后端命令
- [x] 调整更新页面交互与前端服务
- [x] NSIS 更新模式在安装前自动关闭应用
- [x] 同步设计、代码地图、功能地图与 README
- [x] 运行前端构建、Rust 测试与 NSIS 打包验证
- [x] 验收、归档并汇报未验证风险

实现与验证记录（2026-12-26）：

- 手动启动设置：`WindowSettings.svelte` 移除 `disabled={!form.silentStartup}` 和子项缩进 `setting-subcheck`，提示改为「这是独立设置」；`settings.css` 删除不再使用的 `.setting-subcheck`。`showMainWindowOnManualLaunch` 原有独立持久化和启动判定逻辑保持不变。
- 更新后端：新增 `src-tauri/src/update_installer.rs`（`UpdateInstallerStore`、下载进度事件、暂存文件清理、`ShellExecuteW` 以 `/UPDATE` 启动）与 `src-tauri/src/commands/update_installer.rs`（3 个命令）；`app_run.rs` 注入暂存状态，`commands/mod.rs` 注册命令，`Cargo.toml` 添加 Windows Shell 依赖。
- 更新前端：`UpdateSettings.svelte` 改为下载后保存暂存 ID、点击安装调用 `launch_update_installer` 并显示「安装程序已启动。请按向导继续；开始安装前应用会自动退出。」，启动后可重新打开安装程序；`appUpdate.ts` 改用自定义暂存/启动/清理命令，不调用官方 JS `download()`/`install()`。
- NSIS：新增 `CloseRunningAppForUpdate`，在 `Section Install` 开头仅对更新模式（`$UpdateMode = 1`）检测并关闭运行中的 `windows-translator.exe`，然后继续原有安装；非更新安装保留原有运行中提示。完整本地 CI 已用 makensis 成功编译模板并打包。
- 验证：`npm.cmd run build` 通过（178 个模块）；`cargo test --manifest-path src-tauri\Cargo.toml` 通过（19 个测试，含下载事件负载结构和暂存清理测试）；`npm run ci` 通过（`npm ci`、Vite 构建、19 个 Rust 测试、NSIS 安装版打包与更新签名）；无头 Edge CDP 实测设置页：静默启动关闭时手动直接显示可勾选、切换静默启动不改其可编辑性、取消/保存状态正常、保存提示出现，截图布局正常。
- 文档检查：53 个 Markdown 文件本地链接无失效，代码地图路径均存在；`git diff --check` 通过；修改的源码文件均少于 300 行（新增 `update_installer.rs` 201 行），NSIS 模板为既有机理例外（现 1146 行）。全仓 `cargo fmt --check` 仅余 4 个既有无关文件的格式差异，本次新增/修改的 Rust 文件已格式化。
- 未验证与剩余风险：真实 Windows 上的 UAC、向导逐页继续、`Section Install` 触发时自动结束主程序以及取消向导后应用保持运行尚未人工点击验收；暂存文件在应用被强制结束时可能残留于 `%TEMP%`（与官方 updater 原本的临时文件行为同类）。`npm audit` 仍报告 5 个既有前端构建依赖漏洞（4 high、1 critical）。
- 任务 010 完成时版本号保持 `0.3.0`，改动保留在工作区（本地 CI 验证产物不代表已发布版本）。后续用户授权任务 011，已提交、推送并发布 v0.3.1；详见 [011-release-v0.3.1.md](011-release-v0.3.1.md)。
