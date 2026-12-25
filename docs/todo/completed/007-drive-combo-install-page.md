# 007 安装目录页盘符下拉修正

目标：按用户提供的参考图，把安装目录页的「切换盘符」循环按钮改为盘符下拉框；下拉框列出可用固定磁盘，手动选择后更新安装目录。

授权依据：用户于 2026-12-26 报告「切换盘符」交互不正确并提供参考图；随后在确认中选择「同意并发布 v0.2.4（推荐）」，授权范围包含本地 CI、标签和 GitHub Release。

起始状态：`main` 位于 `e10e4ed`，已发布 v0.2.3；工作区干净。

影响分析：
- 只修改 `src-tauri/nsis/installer.nsi` 的自定义目录页控件和回调，保留默认目录、语言页、perMachine、旧 currentUser 清理与更新流程。
- 页面布局改为路径输入框 + 盘符下拉框 + 「浏览...」按钮；盘符选项来自 `BuildFixedDriveList`，选择后把 `$INSTDIR` 更新为 `<盘符>:\Program Files (x86)\Windows Translator`。
- 同步安装器设计、更新设计、产品范围、已知约束、README、代码/功能地图和发布说明。

验收：
- 盘符控件是下拉列表而不是循环按钮；只列可用固定磁盘，并显示当前安装盘符。
- 手动选择盘符后路径输入框立即更新；浏览选择目录后下拉框同步到该固定盘符。
- 默认路径 D: 优先、否则 C: 的逻辑不变；旧 currentUser 清理和 perMachine 行为不变。
- 模板编译通过，版本/文档一致；实际桌面点击仍受当前环境无 UAC 权限限制，需如实记录。

- [x] 确认 nsDialogs 的 ComboBox 与 OnChange 用法
- [x] 替换布局与回调逻辑
- [x] 同步文档、地图与版本
- [x] 编译并验证模板
- [x] 提交、推送并发布 v0.2.4
- [x] 归档任务并汇报

实现与验证记录（2026-12-26）：

- 目录页改为 `NSD_CreateDropList`：路径输入框、盘符下拉框和「浏览...」按钮并排。`FixedDriveList` 驱动下拉选项；`NSD_OnChange` 回调读取下拉框选中索引，映射回固定盘符并更新 `$INSTDIR` 与路径输入框；浏览选择目录后同步选中对应固定盘符。
- 原先的 `InstallDirectorySwitchDrive` 循环按钮函数和 `InstallDirectoryDriveButton` 已移除。默认目录检测、perMachine 配置、语言页、完成页和旧 currentUser 清理保持不变。
- 用系统 NSIS 编译独立目录页测试程序通过（69,359 字节，仅有测试壳未使用函数的告警）；完整 Tauri 打包待发布流程验证。
- 尝试打开测试安装页做下拉交互时，本机 CUA 应用访问审批超时，未获准交互，未重试或绕过。因此下拉选择、路径更新与布局仍需要在真实 Windows 桌面上手工验证。
- 发布与远程核验（2026-12-25 UTC）：发布提交 `0f0944f073d691a69d766e2c0e3eb5efc6d0f49c` 已推送，标签 `v0.2.4`（标签对象 `59e9bba4f53534a207b7d7386922e077fc3749b4`）指向该提交。GitHub Release 为 [v0.2.4](https://github.com/TaoJinGe/Windows-Translator/releases/tag/v0.2.4)，非草稿、非预发布且为 Latest。
- 本地 CI 在发布提交上通过 `npm ci`、Vite 构建、Rust 10 个测试、自定义 NSIS 打包和更新签名（磁盘有限，沿用无调试符号/无增量环境变量）；安装程序的 Windows 签名状态为 `NotSigned`。资产：安装程序 3,467,911 字节，SHA-256 `56712a6ed152d795730b592863544ac6e8f576321eb492a084541ea7af63b03a`；`.sig` 432 字节，SHA-256 `3d697ce36446e5d701b0159df9aa08d0dbe9c8cb9983dccef902e34d0dd49ff2`；`latest.json` 3,607 字节，SHA-256 `2b35791d0ba9002cb7550ebfbb8c179955bce2c223a1e04b0060b3576a3c02be`；`SHA256SUMS.txt` 295 字节，SHA-256 `9dc09ccd9b44764d18808b975c9112365c3c0e480524228a11af1d03e1c6a8b2`。
- 远端重新下载并按 `SHA256SUMS.txt` 核对通过；最新更新入口返回 `version=0.2.4`，`notes` 为字符串，签名与实际 `.sig` 一致，URL 指向 0.2.4 安装包。
- 剩余风险：盘符下拉框的手动选择、路径联动、浏览同步和 UAC/旧 currentUser 清理仍未在真实桌面上手工点击验收（CUA 访问审批超时，未重试）；`npm audit` 仍为 4 high、1 critical，本次未处理；Windows 安装程序仍未配置 Authenticode 代码签名。
