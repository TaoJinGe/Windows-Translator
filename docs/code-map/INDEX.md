# 代码总索引

本文件是项目唯一的代码地图总入口。按「总入口 → 详细索引 → 文件」定位；每条记录使用真实仓库相对路径，并写明职责与修改影响。

规则依据：[docs/RULES.md](../RULES.md) 第 2 节；功能入口见 [功能地图总索引](../flow-map/INDEX.md)；项目知识入口见 [设计文档](../design/README.md)。

## 根目录文件

- `.gitignore` —— 忽略依赖、构建产物、发布产物、本地环境与旧运行配置文件（影响版本控制与本地数据隔离）
- `index.html` —— Vite/WebView 页面入口，挂载 `#app` 并加载前端入口脚本（影响页面启动）
- `package.json` —— npm 脚本与 Svelte、Vite、Tauri 依赖清单，含本地 CI 与发布入口（影响开发、构建、打包和发布命令）
- `package-lock.json` —— npm 依赖锁定文件（影响依赖安装的可复现性；不手改）
- `tsconfig.json` —— TypeScript 严格模式、未使用项检查与前端包含范围（影响前端类型检查）
- `vite.config.ts` —— Vite/Svelte 配置、开发端口 1420 与 `dist` 输出（影响前端运行和构建）
- `AGENTS.md` —— AI Coding Rules v2.5 入口（影响 AI 工作方式，不是业务代码）
- `README.md` —— 项目简介、下载与更新说明、开发命令、本地 CI 与发布说明（影响对外使用说明）

## 资源与脚本

- `public/favicon.svg` —— 浏览器预览与图标源文件（影响 favicon/图标资源）
- `scripts/package.ps1` —— 本地 Windows 打包脚本：调用 Tauri 构建 NSIS 安装版、复制安装程序及更新签名文件到 `release/`，并按固定路径清理构建缓存（影响发布产物生成）
- `scripts/ci.ps1` —— 本地 CI：安装 npm 依赖、构建前端、运行 Rust 测试、清理测试构建缓存并执行 Windows 打包（影响提交与发布前验证）
- `scripts/signing.ps1` —— 更新签名辅助脚本：解析本机更新私钥并设置构建环境变量，缺少私钥时明确失败（影响安装版打包）
- `scripts/release.ps1` —— 发布脚本：核验版本、工作区与远端，运行本地 CI，生成 `latest.json` 与 `SHA256SUMS.txt`，推送标签并创建 GitHub Release（影响正式发布）

## 源码区域

- `src/` —— 前端 Svelte/TypeScript 与全局样式源码目录（影响全部界面、交互与前端状态；详见 [代码详细索引](src/INDEX.md)）
- `src-tauri/` —— Tauri 2 配置、权限、图标与 Rust 后端源码目录（影响桌面应用启动、命令、存储与系统集成；详见 [代码详细索引](src-tauri/INDEX.md)）

## 文档入口

- [开发规则](../RULES.md) —— 项目开发规则与项目属性
- [设计文档](../design/README.md) —— 产品与技术设计知识
- [功能地图](../flow-map/INDEX.md) —— 按功能域定义 FLOW_ID 与链路
- [v0.1.0 发布说明](../releases/v0.1.0.md) —— 首个正式版本的下载、安装、更新与安全说明
- [v0.2.0 发布说明](../releases/v0.2.0.md) —— 安装版迁移、应用内自动更新、下载、安装与安全说明
- [v0.2.1 发布说明](../releases/v0.2.1.md) —— 托盘左键唤出与主窗口缩放修复、下载、安装与安全说明
- [v0.2.2 发布说明](../releases/v0.2.2.md) —— 更新下载/安装分步、NSIS 安装向导、下载与安全说明
- [v0.2.3 发布说明](../releases/v0.2.3.md) —— 安装器默认目录、盘符切换、简体中文语言页、所有用户安装与迁移说明
- [v0.2.4 发布说明](../releases/v0.2.4.md) —— 安装目录页盘符下拉修复、下载、安装与安全说明
- [v0.3.0 发布说明](../releases/v0.3.0.md) —— 静默启动、手动启动直接显示主界面、下载、安装、更新与安全说明
- [v0.3.1 发布说明](../releases/v0.3.1.md) —— 手动启动直接显示设置独立化、更新安装顺序修复、下载、安装、更新与安全说明
- [任务清单](../todo/) —— 进行中的开发任务

## 排除范围

以下内容不作为业务源码逐文件索引：

- `node_modules/`、`dist/`、`release/`、`src-tauri/target*/`：依赖或可再生成的构建、发布产物。
- `src-tauri/gen/`：Tauri 自动生成的权限/能力 schema，不手改。
- `src-tauri/icons/`：平台图标、位图与移动端图标资源，按资源目录整体管理；修改图标影响安装包与窗口图标。
- `.playwright-mcp/`、`.tmp/` 等测试日志或一次性临时目录（如存在）。

业务源码、运行配置与长期脚本均纳入上述源码区域；索引不把 `docs/` 内的规则、设计、索引和任务文档再递归建成代码索引。
