# 功能详细索引：软件更新

覆盖范围：设置页当前版本显示、手动检查更新、分步下载和安装安装版更新，由 NSIS 向导在安装目录内覆盖。上级：[功能地图总索引](../INDEX.md)。

### UPDATE_001 检查并安装安装版更新

FLOW_ID：UPDATE_001
功能名称：在设置页手动检查并安装 Windows 安装版更新
入口：设置页「更新」区域
触发点：页面挂载时读取当前版本；点击「检查更新」；发现更新后点击「下载更新」；下载完成后点击「安装」
客户端文件：`src/frontend/components/UpdateSettings.svelte`、`SettingsPanel.svelte`、`src/frontend/services/appUpdate.ts`
客户端函数或事件：`UpdateSettings.loadVersion` → `getAppVersion`（Tauri 核心 app API）；`check` → `checkAppUpdate` → 官方 Updater `check`；`download` → `downloadAppUpdate` → 官方 Updater `download` 并接收进度；`install` → `installAppUpdate` → 官方 Updater `install`；离页时通过 `closeAppUpdate` 释放尚未安装的更新资源
API/服务端入口：Tauri 核心 app `getVersion`；官方 updater 插件命令 `plugin:updater|check`、`plugin:updater|download`、`plugin:updater|install`；不再使用自定义更新命令
服务端核心文件：`src-tauri/src/app_updater_plugin.rs`、`src-tauri/src/app_run.rs`、`src-tauri/tauri.conf.json`、`src-tauri/capabilities/default.json`；实际更新器实现来自 `tauri-plugin-updater` 2.6.0
数据影响：读取配置中的更新公钥和端点；向 GitHub Releases 的 `latest.json` 请求版本信息，下载安装包到临时位置；不读写 `settings.json` 或 `history.json`，不发送 API Key 或 GitHub Token；安装时由 perMachine NSIS 覆盖所有用户安装目录（默认 D/C 的 `Program Files (x86)\Windows Translator`）；v0.2.3 起安装前清理旧 currentUser 安装
状态变化：挂载后读取当前版本；检查中禁用按钮并显示「正在检查更新…」；有更新时显示新版本号和「下载更新」；下载中显示百分比或字节数，完成后按钮变为「安装」；点击「安装」后应用退出并打开 `basicUi` NSIS 向导，可逐页选择安装目录，完成页默认勾选启动；失败时显示可读错误并保留现有应用
关联功能：无（更新器会重启应用，但不修改设置、历史和翻译状态）
风险等级：中到高（会覆盖应用文件并退出；依赖 GitHub 网络和更新签名密钥；安装程序未配置 Windows 代码签名）
验证方式：本地 CI 应生成 NSIS 安装程序、`.sig` 和可解析的 `latest.json`；已安装当前版本时应显示已是最新版本；发布更高版本后应先下载，按钮变为「安装」，点击后出现安装向导并完成目录选择/覆盖安装，完成页默认勾选启动；当前安装向导（含 UAC、盘符下拉选择和旧 currentUser 迁移）尚未实机点击验证，需如实记录为未验证项
状态：已实现；v0.2.0 已发布，v0.2.2 已发布分步下载/安装与安装向导，v0.2.3 已发布 perMachine 安装与盘符切换，v0.2.4 已发布盘符下拉修正，v0.3.0 已发布静默启动与手动启动直接显示设置；实机点击仍待人工验证，验证记录见任务 005、006、007、008、009
