# 代码详细索引：src-tauri/src/storage

覆盖范围：`src-tauri/src/storage/` 下全部 4 个 Rust 文件。上级：[代码详细索引：src-tauri/src](../INDEX.md)。

- `src-tauri/src/storage/mod.rs` —— 声明并导出历史存储、路径和设置存储模块（影响存储模块组织）
- `src-tauri/src/storage/paths.rs` —— 创建并返回 Tauri `app_config_dir()`；设置文件为 `settings.json`，历史文件为 `history.json`（影响本地数据位置）
- `src-tauri/src/storage/settings_store.rs` —— 读取设置（不存在则默认，读取后归一化）、写入设置 JSON、只更新窗口位置或尺寸字段并保留其他设置；设置文件读写互斥串行化；含测试（影响设置持久化与窗口几何）
- `src-tauri/src/storage/history_store.rs` —— 读取/追加/清空历史 JSON；新记录插入头部，最多保留 50 条；含测试（影响历史数据）
