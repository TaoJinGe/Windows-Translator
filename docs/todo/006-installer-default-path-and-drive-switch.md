# 006 安装器默认目录、盘符切换与向导界面

目标：安装器默认安装到 `D:\Program Files (x86)\Windows Translator`；D 盘不是可用固定磁盘时使用 `C:\Program Files (x86)\Windows Translator`。安装目录页提供独立的「切换盘符」按钮和「浏览...」按钮，并显示简体中文语言选择页与欢迎页。

授权依据：用户于 2026-12-25 提供安装界面参考并提出默认目录、盘符切换和 C 盘回退要求；随后在确认中同意并发布 v0.2.3（包含本地 CI、标签和 GitHub Release）。由于目标目录位于 Program Files (x86)，安装模式采用 `perMachine` 并触发 UAC。

起始状态：`main` 位于 `80f9c5c`，已发布 v0.2.2；工作区干净。

影响分析：
- 安装器：基于 Tauri CLI 2.11.2 的 NSIS 模板制作项目模板，替换默认目录页，加入固定磁盘枚举与盘符切换、默认目录检测、`perMachine` 元数据/权限。
- 升级：新安装器安装到所有用户目录；安装前自动移除旧版 currentUser 目录安装，避免两条安装并存，保留用户数据。
- 更新流程不变：设置页仍为检查更新 → 下载更新 → 安装；Tauri 的 basicUi `/UPDATE` 仍负责打开向导。
- UI：启用 SimpChinese 与安装语言选择页；欢迎页沿用 NSIS 模板。没有应用业务逻辑、数据接口或 SEO 变化。
- 文档：更新 README、安装器设计、更新设计、产品范围、已知约束、代码地图与功能地图。

验收：
- 全新安装默认显示 `D:\Program Files (x86)\Windows Translator`（仅当 D 为可用固定磁盘），否则显示 `C:\Program Files (x86)\Windows Translator`；盘符按钮可在可用固定磁盘间切换并更新目录。
- 安装器显示简体中文语言选择页与欢迎页；目录页有独立的「切换盘符」按钮和「浏览...」按钮。
- 安装使用 all-users 目录并需要管理员授权；旧 currentUser 安装会被自动清理且用户数据保留。
- 本地构建、模板编译、Rust 测试与更新安装回归通过；未实机点完的向导步骤如实记录。

- [x] 核对 Tauri NSIS 模板、可用配置与驱动器检测
- [x] 制作并修改项目 NSIS 模板
- [x] 配置 perMachine、语言选择与模板
- [x] 实现默认目录、盘符切换和旧安装迁移
- [x] 同步文档与代码/功能地图
- [x] 构建、测试并验证安装器行为
- [ ] 提交、推送并发布（待用户确认）
- [ ] 归档任务并汇报

实现与验证记录（2026-12-25）：

- 模板来自 Tauri CLI 2.11.2 的 `crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi`（上游 971 行，SHA-256 `ee84148e405adc4d736a46456dd8345a644751bd1f28a335dd7fd833a32d7c3e`），保存为 `src-tauri/nsis/installer.nsi`（本项目版本 1115 行；因保留上游完整模板而超过 300 行推荐上限）。本地只改动变量声明、默认目录页和盘符切换函数、`.onInit` 默认目录、`Section Install` 旧 currentUser 清理。
- `tauri.conf.json` 设置 `installMode: perMachine`、`template: nsis/installer.nsi`、`languages: ["SimpChinese"]`、`displayLanguageSelector: true`。Tauri 以 Tauri 配置目录为模板相对基准；绝对路径仅用于诊断，最终配置使用相对路径。
- 本地 `npm run package` 已通过完整 Tauri 构建和 NSIS 编译，生成含自定义页面的 0.2.2 测试安装器（版本尚未提升时）。独立 NSIS 逻辑测试确认本机 D: 是无介质光驱（类型 5）、固定磁盘为 C，默认目录得到 `C:\Program Files (x86)\Windows Translator`。
- 默认目录、盘符切换、浏览按钮、UAC 和旧 currentUser 静默卸载尚未在实机 UI 上点击验证；当前环境未提升管理员权限，没有执行 UAC/向导流程。实机验证前不能把模板编译成功等同于完整安装验收。
