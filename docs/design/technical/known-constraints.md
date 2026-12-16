# 已知实现差异与待确认事项

本文件记录从当前代码确认的事实，便于后续开发核对。它们不是已批准的需求，也不代表已经获得修复授权。

## 窗口置顶持久化

- `src-tauri/src/config/app_settings_normalize.rs` 在读取设置时会把 `always_on_top` 置为 `false`；保存设置当次会应用置顶，但重启后不会保留。
- 窗口失焦时也会取消置顶。
- 影响：设置页提供了「窗口置顶」选项，但用户会看到保存成功而后重启失效。
- 关联：`WINDOW_007`、`SETTINGS_001`、`SETTINGS_002`。需确认是缺陷还是有意行为。

## 历史页刷新与异步写入

- 历史写入在翻译成功后通过 `spawn_blocking` 异步执行；前端历史列表不会自动更新，进入历史页也不读取。
- 用户必须在历史页点击「刷新」。如果刷新恰好发生在写入完成前，新记录可能尚未出现。
- 影响：用户可能认为翻译没有记入历史。
- 关联：`TRANSLATE_001`、`HISTORY_001`。

## 页面状态与进行中的请求

- 切换主导航会销毁当前面板，翻译输入/译文或未保存的设置表单不会保留。
- 清空翻译区只清理本地文本，不取消正在进行的 `translate_text` 请求；请求完成后译文仍可能回填。
- 关联：`NAV_001`、`TRANSLATE_001`、`TRANSLATE_004`。

## 流式输出

- 后端流式事件发出的是模型原始增量，最终返回结果时才执行 `<think>` 清理。因此流式阶段界面可能短暂显示思考标签或思考内容。
- 前端是否监听流事件由 `settingsStore.streamOutput` 决定，后端是否流式由磁盘设置决定；两者在未保存期间可能不一致。
- 前端未使用 `done` 事件，最终结果完全以命令返回值为准。
- 关联：`TRANSLATE_001`。

## 类型与错误处理

- `src/frontend/components/HistoryItem.svelte` 从 `src/frontend/types/history.ts` 以 `HistoryItem` 名称导入类型，但该模块只导出 `TranslationHistoryItem`。类型检查会报告该成员不存在；Vite 构建会剥离类型导入，因此不会暴露此问题。
- 本地 CI 只执行 Vite 构建与 Rust 测试，不运行前端类型检查，因此上述类型错误不会被当前 CI 捕获。
- 历史刷新、清空和复制按钮的异步调用多数没有前端 catch；失败可能成为未处理的 Promise rejection。`AppStartup` 读取设置失败时只记录控制台。
- 浏览器预览保存设置会在内存中更新并显示「设置已保存」，但不会落盘；翻译命令也没有浏览器降级。
- 关联：`HISTORY_001`、`HISTORY_002`、`HISTORY_003`、`SETTINGS_001`、`SETTINGS_002`。

## 未使用或仅预留的代码

- `WindowHeader.svelte` 当前未被 `App.svelte` 引用；`IconButton.svelte` 只被该组件使用，`.icon-button` 没有对应样式。
- `.preset-row` 样式没有对应组件。
- 后端注册了 `toggle_main_window` 和 `update_global_hotkey`，但当前前端没有调用入口。
- 这些内容并非业务运行所必需；后续是否删除或重新接入需要单独任务确认。

## 更新检查与发布

- 检查更新只查询 GitHub 最新稳定 Release 的版本并打开发布页，不会下载、安装或执行安装包；因此应用内不校验安装包签名，也没有自动回滚逻辑。
- GitHub API 使用未认证请求，会受共享速率限制；受限或离线时显示错误，不应把它当成「已是最新版本」。
- 发布依赖本地 CI 构建 Windows 产物，不配置 GitHub Actions；安装包当前未配置 Windows 代码签名，Release 说明必须如实标注，用户需要核对 `SHA256SUMS.txt`。
- 检查更新不会在启动时执行，也没有后台检查；如未来启用自动检查或自动更新，需要新任务明确授权并补充签名、回滚和数据保护设计。

## 依赖安全审计

- 2026-12-16 发布验证时 `npm audit` 报告 5 个 high 严重级别告警，位于当前前端构建依赖链（`vite` 6.4.3、`postcss`、`devalue`、`nanoid`、`source-map-js`）。它们属于开发/构建工具依赖，运行时使用已构建产物。
- 本次未跨主版本升级构建工具，以避免未经评估的构建链变更；后续应单独评估升级并重新运行本地 CI。

## 当前验证基线

- 后端存在设置读写、窗口位置保留、历史 50 条上限、SSE 解析、思考标签清理、更新版本比较和发布页面 URL 校验的 Rust 测试；真实 GitHub API 检查为默认忽略的网络测试。
- 本地 CI 入口为 `scripts/ci.ps1`，执行依赖安装、前端构建、Rust 测试和 Windows 打包；不配置 GitHub Actions。
- 前端没有 test/lint/typecheck 脚本；本地 CI 不执行前端类型检查。
