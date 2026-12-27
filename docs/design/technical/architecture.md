# 架构与运行机制

## 技术栈

- 桌面壳与后端：Tauri 2（`tauri` 2.11.2）；Rust 2021 edition。
- 前端：Svelte 5、TypeScript 5、Vite 6。
- 网络：Rust `reqwest` 直接调用 OpenAI 兼容的 Chat Completions 接口（支持 JSON 响应和 SSE 流）；Tauri Updater 负责检查、下载和校验安装版更新。
- 系统能力：Tauri 剪贴板、全局快捷键、官方更新器（Windows NSIS）和开机自启动插件；系统托盘由 Tauri 内置能力提供。
- 本地持久化：JSON 文件，无数据库。

## 进程与职责边界

### 前端（`src/frontend/`）

- 负责界面渲染、局部交互状态、设置/历史 store，以及通过服务层调用后端命令。
- 所有 Tauri `invoke` 和 `listen` 都封装在 `src/frontend/services/`，组件不直接调用 Tauri API。
- 当前主视图由 `appState` store 管理，没有路由库；切换视图会销毁旧面板组件。
- 样式统一从 `src/styles/app.css` 导入，按基础、布局、控件和业务分片组织。

### 后端（`src-tauri/src/`）

- 负责应用生命周期、窗口和托盘、全局快捷键、开机自启动、设置/历史文件、HTTP 翻译、更新器注册和流事件。
- Tauri Builder 在 `app_run.rs` 中组装：HTTP 客户端、剪贴板、全局快捷键与更新器插件、setup 回调、窗口事件和命令处理器。
- 外部 API 的唯一调用方是 Rust 后端；前端不直接访问模型 API，也不持有除设置输入外的网络配置。

### 前后端契约

- 前端通过 14 个自定义 Tauri command 访问后端，并通过官方 app/updater JS API 读取版本、检查更新；通过 2 个事件接收后端通知。
- 命令参数和返回值使用 camelCase 序列化；设置、翻译请求和返回类型在前后端各自定义并需保持一致。
- 业务服务的详细信息见 [代码详细索引：services](../../code-map/src/frontend/services/INDEX.md)；接口清单见 [数据与接口](data-and-interfaces.md)。

## 启动链路

1. `src-tauri/src/main.rs` 调用库入口 `run()`；库入口转发到 `app_run.rs`。
2. `app_run.rs` 创建 Builder，注入共享 HTTP 客户端与更新安装暂存状态，安装剪贴板、全局快捷键与更新器插件，并注册 setup、窗口事件和命令处理器；在 `RunEvent::Exit` 回调中补存窗口位置与尺寸。
3. `setup_app()` 安装开机自启动插件；插件给开机启动注册命令附加 `--autostart` 参数。读取本地设置后，按 `launchAtStartup` 同步自启动，应用启动窗口偏好、创建托盘并注册全局快捷键。
4. Tauri 主窗口在 `tauri.conf.json` 中以 `visible: false` 创建，避免启动时闪烁。
5. Svelte 根组件挂载后，`AppStartup` 读取设置（失败仅记录控制台），再调用 `should_show_main_window_on_startup` 判断是否自动显示窗口；返回 `true` 时才调用 `show_main_window`。

当前实现中，后端 setup 也会读取设置用于窗口偏好、托盘和快捷键初始化，前端随后再次读取设置到 store。

启动可见性由启动来源和设置共同决定：静默启动关闭时始终自动显示主窗口；静默启动开启时，带 `--autostart` 的开机启动始终只驻留托盘，手动启动仅在 `showMainWindowOnManualLaunch` 开启时显示主窗口。命令查询只读，不修改设置；查询失败时前端回退为显示主窗口，托盘与热键唤出不受该自动显示规则影响。

## 翻译与历史链路

1. `TranslatePanel` 调用 `runTranslation`，后者通过 `translator` 读取前端设置并校验 API Key。
2. 翻译服务按需监听 `translation-stream`，调用 `translate_text`；请求由 Rust 构造并发送到 `{apiBaseUrl}/chat/completions`。
3. 非流式请求解析标准 Chat Completions JSON；流式请求按 SSE 事件解析增量，并通过 `translation-stream` 发给前端。
4. 后端在完成后去除 `<think>` 区块并返回最终译文；成功时构造历史条目，在阻塞线程池中异步追加到 `history.json`。
5. 前端以命令返回值为最终译文，流式增量只用于展示；历史页需要用户手动刷新才能看到新记录。

翻译链路详见 [TRANSLATE_001](../../flow-map/translation/INDEX.md)；历史读写见 `HISTORY_001`/`HISTORY_002`。

## 更新检查

1. 设置页挂载 `UpdateSettings`，通过 `@tauri-apps/api/app` 的 `getVersion` 读取当前版本；此步骤不访问网络。
2. 用户点击「检查更新」后，前端服务调用官方 `@tauri-apps/plugin-updater` 的 `check()`，由 Rust 侧 updater 插件请求配置的 `latest.json` 端点并用 SemVer 比较版本。
3. 发现新版本时，前端显示版本号和「下载更新」；用户点击后调用 `prepare_update_installer`，由 Rust 使用公开的 `Update::download` 下载并按配置公钥校验 `.sig` 更新签名，将安装程序写入受控临时目录。下载完成后按钮变为「安装」，此时不安装。
4. 用户点击「安装」后调用 `launch_update_installer`，以 `/UPDATE` 启动 NSIS `basicUi` 安装向导；此时应用保持运行。用户继续向导，NSIS 在 `Section Install` 开头自动关闭正在运行的主程序，然后继续安装；不传 `/P` 或 `/R`，不进行静默安装或自动重启。完成页默认勾选启动新版本。
5. 检查状态、下载进度和错误只保存在当前界面；应用不自动在启动时检查，也没有后台轮询。

实现设计见 [软件更新检查与发布](software-update.md)，链路定义见 [UPDATE_001](../../flow-map/update/INDEX.md)。

## 系统集成

- **主窗口**：显示时先恢复最小化，再调用 `show` 并聚焦；关闭请求被拦截，按 `closeAction` 隐藏到托盘或最小化到任务栏。
- **托盘**：菜单处理显示/隐藏、设置、退出；左键点击图标始终显示主窗口并置前，不切换隐藏。托盘事件由 Rust 直接处理。
- **全局快捷键**：启动时注册持久化的 `hotkey`；设置变化时先注销再注册新键，失败尝试恢复旧键。该快捷键只切换窗口，不触发翻译。
- **开机自启动**：使用 `tauri-plugin-autostart`；注册命令固定附加 `--autostart` 参数，用于区分开机启动和手动启动。设置变化时和启动时都按 `launchAtStartup` 同步；静默启动不会强制注册开机自启。
- **静默启动**：勾选时会同时勾选开机自启动（可再单独取消）；开机启动仅常驻托盘，手动启动默认也只常驻托盘。「手动启动时直接打开主界面」是始终可编辑的独立设置，勾选后手动启动直接显示主窗口。
- **窗口位置**：仅在启用 `rememberWindowPosition` 且保存了坐标时恢复；关闭请求和托盘退出时尝试写回位置。
- **窗口大小**：启用 `rememberWindowSize` 时，`Resized` 事件经 300ms 防抖写入主窗口物理内部宽高；关闭请求、托盘退出、成功保存设置和 `RunEvent::Exit`（含系统关机路径）时立即补存。启动时按保存的物理内部宽高调用 `set_size` 恢复；最小化或 0 尺寸不保存，未保存过宽高时使用默认尺寸。设置文件读写通过互斥锁串行化，避免后台尺寸写入与保存设置并发覆盖。
- **设置**：设置文件读写、默认值、归一化和语言对校验均在 Rust 侧；前端 `settingsStore` 保存运行时副本。
- **软件更新**：检查更新由用户在设置页手动触发；更新器固定从当前仓库 `latest.json` 获取稳定版本，校验签名后先将安装程序暂存到临时目录；点击「安装」先打开 NSIS 向导，开始安装前才关闭应用并在用户安装目录内覆盖，不保留便携 EXE。

## 主窗口布局

- `.app-shell` 填满主窗口视口并固定 14px 内边距；窗口头部、语言栏、操作栏和面板间距不随窗口尺寸改变。
- 翻译页的两个文本域各占一份剩余高度并填满面板宽度；文本域自身 `resize: none`，尺寸只由外侧窗口边框驱动。
- 设置页和历史页在面板内部纵向滚动（`overflow-y: auto`），防止较长内容撑出整页；应用外壳本身不滚动。
- 主窗口未设置最小尺寸；窗口极小时文本域会继续压缩，当前未定义最小窗口约束。

## 构建与质量现状

- 前端构建：`npm run build` 调用 Vite，输出到 `dist/`；开发时 `npm run dev` 使用固定端口 1420。
- Tauri 开发与打包：`npm run tauri dev`；`npm run package` 通过 `scripts/package.ps1` 构建 NSIS 安装版，并把安装程序及 `.sig` 复制到 `release/`，不再输出便携 EXE 或 MSI。打包需要本机更新签名私钥。
- 本地 CI：`npm run ci` 通过 `scripts/ci.ps1` 安装依赖、构建前端、运行 Rust 测试、清理测试构建缓存并打包 Windows 产物；不使用 GitHub Actions。
- 发布脚本：`scripts/release.ps1` 要求干净且已同步的 `main`、正式发布授权和 GitHub 认证，运行本地 CI，生成 `latest.json` 和校验和，推送版本标签并创建 GitHub Release。
- 后端当前有 Rust 单元测试（21 个通过），覆盖设置文件、窗口尺寸写入与校验、启动来源与静默可见性、更新下载事件与暂存清理、历史条数限制、SSE 解析和思考标签过滤。
- 更新器使用 `tauri-plugin-updater` 2.6.0 与 `@tauri-apps/plugin-updater` 2.6.0；Tauri CLI 要求两者主次版本一致。
- 前端 `package.json` 没有测试、lint 或独立类型检查脚本，本地 CI 只验证 Vite 构建。
- 前端可在浏览器预览中调试界面，但大多数 Tauri 命令会降级或失败，不能完成真实翻译和持久化。
