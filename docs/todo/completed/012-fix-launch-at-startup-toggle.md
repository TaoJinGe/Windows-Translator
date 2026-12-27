# 012 修复静默启动时无法取消开机自启动

目标：允许用户在开启「静默启动」时单独取消「开机自启动」，保存后不再注册开机自启；静默启动只控制启动时是否显示主界面。

授权依据：用户于 2026-12-27 报告「开机启动选项无法取消勾选」并提供界面截图，要求修复。本次未授权 Git 提交、推送或正式发布。

起始状态：`main` 位于 `079a715`，与 `origin/main` 同步，工作区干净；最新已发布版本为 `v0.3.1`；无进行中 todo。

影响分析：
- `SETTINGS_002`：`WindowSettings.svelte` 移除「开机自启动」的 `disabled={form.silentStartup}`，保留勾选静默启动时自动勾选开机自启动的便捷行为，但用户可再单独取消；更新提示为可单独取消。
- `SETTINGS_001`、`STARTUP_001`：删除读取/保存时「静默启动开启则强制 `launch_at_startup = true`」的归一化；开机自启注册与 `sync_launch_at_startup` 只由 `launchAtStartup` 决定，不再使用 `launchAtStartup || silentStartup`。
- 不修改设置字段、默认值、版本号或静默启动的主窗口可见性规则；不新增 FLOW_ID。
- 同步测试、README、产品范围、架构、数据与接口、已知约束、代码地图与功能地图。

验收：
- 开启「静默启动」时，「开机自启动」仍可点击取消并保存，保存后的设置同时为 `silentStartup = true`、`launchAtStartup = false`。
- 保存取消后，开机自启动同步会禁用系统启动项；下次启动时的 setup 不会因为静默启动仍开启而重新启用。
- 静默启动的主窗口显示规则不变：手动启动默认仅托盘，勾选「手动启动时直接打开主界面」后手动启动显示主窗口。
- 关闭静默启动时开机自启动仍独立可勾选；读取旧设置不再把 `launchAtStartup` 强制写回 true。
- 前端构建与 Rust 测试通过，文档/地图同步并归档。

- [x] 建立任务并定位界面禁用、读取/保存归一化与开机自启同步链路
- [x] 解除界面禁用和后端强制/OR 耦合
- [x] 更新测试与文档、代码地图、功能地图
- [x] 运行前端构建、Rust 测试与界面交互验证
- [x] 验收、归档并汇报

实现与验证记录（2026-12-27）：

- 界面：`WindowSettings.svelte` 删除「开机自启动」的 `disabled={form.silentStartup}`，勾选「静默启动」仍会便捷地同时勾选「开机自启动」，但用户可单独取消；提示同步说明「可再单独取消」。
- 后端：删除 `AppSettings::normalize_startup_flags` 及读取/保存时对 `launch_at_startup` 的强制归一化；`startup::autostart_enabled` 只返回 `launch_at_startup`，因此保存取消后 `sync_launch_at_startup` 会禁用开机启动项，setup 也不会因静默启动仍开启而重新注册。
- 测试：`cargo test --manifest-path src-tauri\Cargo.toml` 通过（19 个测试）；其中 `autostart_follows_launch_at_startup_independently` 与 `silent_startup_does_not_force_launch_at_startup` 覆盖本次回归。`npm.cmd run build` 通过（178 个模块）。
- 界面验证：Vite 预览 + 无头 Edge CDP 实测：初始静默启动关闭；勾选静默启动后开机自启动自动勾选且不再禁用；取消开机自启动后保存，状态为 `silentStartup=true`、`launchAtStartup=false`；切换页面再返回设置页，开机自启动仍为未勾选且可编辑；提示文案与截图布局正常。
- 文档检查：56 个 Markdown 文件本地链接无失效，代码地图路径均存在；`git diff --check` 通过；修改的源码均在 300 行以内（`startup.rs` 117 行、`settings_store.rs` 168 行）。全仓 `cargo fmt --check` 仅余 4 个既有无关文件的格式差异，本次修改的 Rust 文件已格式化。
- 未验证与剩余风险：未在真实 Windows 注销/重启登录会话中验证任务计划/启动项注册状态，也未实际改写当前用户的 HKCU Run；需在实机确认取消后开机不自启、勾选后按静默规则启动。版本号保持 `0.3.1`（本次缺陷尚未发布）；未获提交、推送或发布授权，改动保留在工作区。
- 后续：用户于 2026-12-28 授权任务 014，已随 v0.4.0 提交、推送并发布；详见 [014-release-v0.4.0.md](014-release-v0.4.0.md)。
