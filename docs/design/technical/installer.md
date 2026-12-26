# Windows 安装器与自定义 NSIS 模板

状态：已实现并发布；v0.2.3 引入（任务 006），v0.2.4 将盘符控件改为下拉选择（任务 007）；任务 010 在当前工作树加入更新模式开始安装前自动关闭主程序（尚未发布）。

## 交付与权限

- Windows x64 仅使用 NSIS 安装版，安装模式为 `perMachine`（所有用户）。安装与每次更新会触发 Windows UAC 管理员授权；卸载信息保存在 HKLM。
- 默认目录：检测到固定磁盘 D: 时使用 `D:\Program Files (x86)\Windows Translator`；否则使用 `$PROGRAMFILES32\Windows Translator`，在 x64 Windows 上即 `C:\Program Files (x86)\Windows Translator`。D 盘为光驱、无介质或非固定磁盘时不会选中。
- 目录页是自定义 NSIS 页面：可编辑路径，提供盘符下拉框和「浏览...」按钮；下拉框列出 C–Z 的可用固定磁盘，手动选择后自动把目录设为 `<盘符>:\Program Files (x86)\Windows Translator`。路径输入框与盘符下拉框并排，浏览选择目录后会同步下拉框。离开页面前校验带盘符的绝对路径，并预创建安装文件夹。
- 安装器使用 `SimpChinese` 语言并开启语言选择页；欢迎页、目录页、安装页和完成页沿用或扩展 Tauri 的 NSIS 向导。完成页「运行 Windows Translator」默认勾选。

## 模板来源与维护

- 模板文件：`src-tauri/nsis/installer.nsi`，来自 Tauri CLI 2.11.2 的 `crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi`（上游 SHA-256 `ee84148e405adc4d736a46456dd8345a644751bd1f28a335dd7fd833a32d7c3e`）；`bundle.windows.nsis.template` 使用相对 Tauri 配置目录的 `nsis/installer.nsi`。
- 本地改动集中在：顶部说明、自定义页面变量与函数、目录页替换、`.onInit` 默认目录、`Section Install` 旧 currentUser 清理，以及更新模式在 `Section Install` 开头的 `CloseRunningAppForUpdate`。
- 该模板源自上游 971 行的完整脚本，本项目版本 1146 行，超过 300 行推荐上限；保留单一文件是为了不破坏 Tauri 的 Handlebars 渲染顺序和 NSIS 页面/宏结构，属于技术必需的例外。升级 Tauri CLI 时必须重新取得对应版本的官方模板，人工比对后合并本地改动，再重新打包验证。
- 更新模式仍以 `basicUi` 向导和 `/UPDATE` 参数运行；不传 `/P`、`/S` 或 `/R`。应用内由自定义命令经 `ShellExecuteW` 启动，不调用官方 updater 的即退流程；用户继续向导时应用保持运行，进入 `Section Install` 后才关闭。下载/暂存分步流程见[软件更新设计](software-update.md)。

## 旧 currentUser 安装迁移

- v0.2.2 及更早版本默认把应用安装在当前用户目录并写入 HKCU 卸载信息。v0.2.3 的 perMachine 安装器在复制文件前读取 HKCU 下同名卸载项和安装路径，通过旧卸载器 `/S _?=<旧目录>` 自动移除旧安装，然后继续写入新目录。
- 旧设置与历史位于用户数据目录，安装器不删除；旧卸载器在静默模式也不会删除应用数据。
- 如果旧卸载器返回非零退出码，安装器停止并提示先在 Windows「应用」中手动卸载后重试，不继续制造两套安装。
- 迁移只覆盖旧 NSIS currentUser 安装；旧 MSI 仍需用户手动卸载。

## 验证与限制

- 本地 `npm run package` 已能编译该模板并生成 NSIS 安装程序；独立 NSIS 测试确认本机（D 为无介质光驱）默认目录为 `C:\Program Files (x86)\Windows Translator`，固定磁盘列表为 C。
- 当前环境未提升管理员权限，也没有可用的系统级 UI 自动化权限，因此没有实机点完 UAC＋安装向导全流程；发布后需在 Windows 桌面上验证语言页、欢迎页、盘符下拉框和 UAC。
- 更新模式自动关闭应用、安装向导先显示后安装的顺序尚未在真实 Windows 安装环境中人工点完；已计划通过本地 CI 编译模板与打包验证。
- 安装程序仍未配置 Windows Authenticode 代码签名；Tauri 更新签名只用于更新器校验安装包完整性。
