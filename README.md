# Windows Translator

轻量 Windows AI 翻译工具 MVP，使用 Tauri 2、Svelte、TypeScript、Rust 和 Vite。

当前实现范围：Phase 1 到 Phase 3。

## 下载与更新

正式版本发布在 [GitHub Releases](https://github.com/TaoJinGe/Windows-Translator/releases/latest)。自 v0.2.0 起使用 Windows x64 NSIS 安装版交付，不再发布便携 EXE 或 MSI；Release 提供安装程序、同版本 `.sig`、`latest.json` 和 `SHA256SUMS.txt`。

首次使用请下载安装程序并按向导安装。自 v0.2.3 起安装模式为所有用户（需要管理员授权），默认安装到 D:\Program Files (x86)\Windows Translator；如果 D 盘不是可用固定磁盘，则使用 C:\Program Files (x86)\Windows Translator。安装目录页提供盘符下拉框（列出可用固定磁盘）和「浏览...」按钮。如果你使用的是 v0.1.0 便携 EXE，请手动安装一次当前安装版（v0.2.0 或更新版本）；安装完成后旧 EXE 可删除。如果你曾安装 v0.1.0 的 MSI，请先在 Windows 的「应用」中卸载旧 MSI，再运行当前安装程序，避免保留两套安装。

从 v0.2.2 及更早的当前用户安装版升级时，安装器会先移除旧版本（设置与翻译历史保留），再安装到新的所有用户目录。

安装后在「设置 → 更新」可以查看当前版本，点击「检查更新」。发现新版本后先点击「下载更新」；下载并校验完成后按钮变为「安装」，点击后先打开 NSIS 安装向导，按向导逐步继续；到开始安装前应用会自动退出，随后完成安装并在完成页启动新版本。不需要另外保存第二个应用 EXE。应用不会在启动时自动检查，也不会在未点击的情况下下载或安装。

安装程序未配置 Windows 代码签名，Windows 可能显示未知发布者提示；更新包另有 Tauri 更新签名，应用会在安装前校验。请核对 Release 说明和 `SHA256SUMS.txt`。

## 启动与托盘

设置页「窗口」区域提供以下启动选项：

- 勾选「静默启动」时会同时勾选「开机自启动」，但「开机自启动」仍可单独取消；开机后只在右下角托盘显示图标，不自动显示主窗口。取消「开机自启动」后不注册开机启动，但开启静默启动时的手动启动仍按静默规则处理。
- 「手动启动时直接打开主界面」是独立设置，无论是否开启静默启动都可以勾选或取消。开启静默启动且未勾选此项时，手动启动只显示托盘图标；勾选后手动启动直接显示主窗口，但开机启动仍只常驻托盘。
- 关闭「静默启动」后，手动启动恢复为直接显示主窗口；是否开机自启动由「开机自启动」控制。已开启的开机自启动不会因关闭静默启动而自动取消。

上述启动选项保存后下次启动生效。无论是否静默启动，仍可通过托盘图标、托盘「设置」或全局快捷键显示主窗口。

## 窗口大小

设置页「窗口」区域可勾选「记住上次窗口大小」。开启并保存后，拖动窗口边缘调整的大小会在变化稳定后保存，并在关闭、托盘退出或系统关机后下次启动时恢复；没有保存过宽高时使用默认大小。取消勾选后不再恢复已保存的宽高。

## 开发

```bash
npm install
npm run dev
npm run tauri dev
```

## 打包

```bash
npm run package
```

该命令会构建 NSIS 安装版，并把 `release/windows-translator-setup-<版本>-x64.exe` 及其 `.sig` 复制到根目录 `release/`。它不会生成便携 EXE 或 MSI。

需要本机安装 Rust 工具链；打包还需要更新签名私钥。

## 更新签名私钥

打包和发布默认读取 `%USERPROFILE%\.tauri\windows-translator.key`；对应口令由 Windows DPAPI 加密保存在同目录 `windows-translator.key.pass`，脚本会自动读取并设置 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`。也可用环境变量 `TAURI_SIGNING_PRIVATE_KEY` 指定私钥路径或内容，并用 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` 指定口令。公钥写在本项目 `src-tauri/tauri.conf.json` 的 `plugins.updater.pubkey` 中，必须与私钥配对。

私钥和口令只保存在本机，不要提交到仓库、Release 或日志中。请备份私钥、对应 `.pub` 和口令；口令文件由当前 Windows 用户加密，迁移到其他电脑或用户账户前，请在原账户下解密导出并存入密码管理器。丢失私钥或口令后将无法向已安装用户发布后续更新。

## 本地 CI

```powershell
npm run ci
```

该命令依次安装前端依赖、构建前端、运行 Rust 测试并打包 Windows 安装版，产物位于 `release/`。打包需要更新签名私钥；提交和发布前必须通过。

## 发布

发布由维护者在取得正式发布授权后执行：

```powershell
npm run release
```

脚本要求工作区干净、`main` 已与 `origin/main` 同步、`docs/releases/vX.Y.Z.md` 已准备，并需要已认证且具备仓库发布权限的 GitHub CLI（`GH_TOKEN` 或 `gh auth login`）。脚本会再次运行本地 CI，生成 `release/SHA256SUMS.txt` 和 `release/latest.json`，上传安装程序、`.sig`、清单与校验和，推送版本标签并创建 GitHub Release。
