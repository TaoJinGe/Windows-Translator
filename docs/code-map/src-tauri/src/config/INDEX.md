# 代码详细索引：src-tauri/src/config

覆盖范围：`src-tauri/src/config/` 下全部 12 个 Rust 文件。上级：[代码详细索引：src-tauri/src](../INDEX.md)。

- `src-tauri/src/config/mod.rs` —— 声明并导出设置、默认值和语言对模块（影响配置模块组织）
- `src-tauri/src/config/app_config.rs` —— `AppSettings` 结构：版本、API、模型、源/目标语言、默认语言对、三类快捷键、窗口/流式/自启动/静默启动/手动直接显示/位置/尺寸/关闭行为字段；camelCase 序列化（影响设置 JSON 契约）
- `src-tauri/src/config/app_settings_default.rs` —— `Default for AppSettings`，从常量模块生成默认配置（影响首次启动和缺失字段）
- `src-tauri/src/config/app_settings_normalize.rs` —— 读取设置时迁移旧版本、补齐空语言/空默认对、校验语言对并设置版本；不强制改写 `launch_at_startup`；当前还会无条件把 `always_on_top` 置为 `false`（影响启动读取到的设置；关联 FLOW_ID：`SETTINGS_001`、`SETTINGS_002`）
- `src-tauri/src/config/app_settings_language_pair.rs` —— 从 `default_language_pair` 解析默认互译语言对，格式不合法时回退 `zh-CN`/`en`（影响自动目标语言提示）
- `src-tauri/src/config/default_api.rs` —— 默认 API Base URL 常量 `https://api.openai.com/v1`
- `src-tauri/src/config/default_model.rs` —— 默认模型常量 `gpt-4o-mini`
- `src-tauri/src/config/default_languages.rs` —— 默认源/目标语言（均为 `auto`）与默认语言对 `zh-CN|en`
- `src-tauri/src/config/default_hotkeys.rs` —— 默认全局/翻译/清空快捷键常量
- `src-tauri/src/config/default_window.rs` —— 默认置顶、流式、自启动、静默启动、手动直接显示、位置/尺寸记忆与关闭行为常量
- `src-tauri/src/config/default_settings_version.rs` —— 当前设置版本常量 `4`
- `src-tauri/src/config/language_pair.rs` —— 判断具体语言及 `语言|语言` 对是否合法（影响设置归一化和提示词）
