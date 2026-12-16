# Windows Translator

轻量 Windows AI 翻译工具 MVP，使用 Tauri 2、Svelte、TypeScript、Rust 和 Vite。

当前实现范围：Phase 1 到 Phase 3。

## 下载与更新

正式版本发布在 [GitHub Releases](https://github.com/TaoJinGe/Windows-Translator/releases/latest)，Release 提供 Windows MSI 安装包、EXE 可执行文件和 SHA-256 校验和。

在「设置 → 更新」可以查看当前版本，并手动检查 GitHub Releases 上的最新稳定版本。发现新版本后会显示「打开下载页」，由你下载后手动安装。当前不会在启动时自动检查，也不会自动下载、安装或替换应用。

当前安装包未配置代码签名，Windows 可能显示未知发布者提示；请核对 Release 说明和 SHA-256 后再运行。

## 开发

```bash
npm install
npm run dev
npm run tauri dev
```

## 打包

```bash
npm run build
npm run tauri build
```

推荐使用：

```bash
npm run package
```

该命令会构建 Tauri 应用，并把最终 EXE 和 MSI 复制到根目录 `release/`。

需要本机安装 Rust 工具链后才能运行 Tauri 命令。

## 本地 CI

```powershell
npm run ci
```

该命令依次安装前端依赖、构建前端、运行 Rust 测试并打包 Windows 产物，产物位于 `release/`。提交和发布前必须通过。

## 发布

发布由维护者在取得正式发布授权后执行：

```powershell
npm run release
```

脚本要求工作区干净、`main` 已与 `origin/main` 同步、`docs/releases/vX.Y.Z.md` 已准备，并需要已认证且具备仓库发布权限的 GitHub CLI（`GH_TOKEN` 或 `gh auth login`）。脚本会再次运行本地 CI，生成 `release/SHA256SUMS.txt`，推送版本标签并创建 GitHub Release。
