# 代码详细索引：src/frontend/types

覆盖范围：`src/frontend/types/` 下全部 6 个类型与选项文件。上级：[代码详细索引：src/frontend](../INDEX.md)。

- `src/frontend/types/settings.ts` —— `AppSettings` 接口与前端默认设置（含 API、语言、快捷键、窗口和运行偏好；影响设置/翻译/启动流程）
- `src/frontend/types/translation.ts` —— 翻译请求、响应和流式事件类型（关联 FLOW_ID：`TRANSLATE_001`）
- `src/frontend/types/history.ts` —— 单条历史记录类型，字段与后端 camelCase 序列化对应（影响历史读写和展示）
- `src/frontend/types/models.ts` —— 模型选项、服务商选项与内置 MiniMax/OpenAI/DeepSeek/Qwen/Moonshot/自定义预设（影响设置页模型选择）
- `src/frontend/types/languages.ts` —— 源语言选项、默认互译语言对选项（影响翻译页和设置页语言选择）
- `src/frontend/types/update.ts` —— 更新检查返回类型：当前版本、最新版本、是否有更新和 Release 页面地址（关联 FLOW_ID：`UPDATE_001`）
