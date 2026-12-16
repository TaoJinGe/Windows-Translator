# 代码详细索引：src-tauri/src/api

覆盖范围：`src-tauri/src/api/` 下全部 8 个 Rust 文件。上级：[代码详细索引：src-tauri/src](../INDEX.md)。

- `src-tauri/src/api/mod.rs` —— 声明并导出 OpenAI 请求、客户端、提示词、SSE 解析、流事件和思考过滤模块（影响翻译模块组织）
- `src-tauri/src/api/openai_client.rs` —— 分别执行非流式与流式翻译：以 Bearer 认证请求 `/chat/completions`，处理 HTTP 状态、读取响应/SSE、累计译文、清空 `<think>` 内容、发送流事件（关联 FLOW_ID：`TRANSLATE_001`）
- `src-tauri/src/api/openai_request.rs` —— 拼接 Chat Completions URL，构造包含 system/user 消息、temperature 0.2 和可选 stream 字段的请求体（关联 FLOW_ID：`TRANSLATE_001`）
- `src-tauri/src/api/openai_types.rs` —— 非流式与流式 Chat 请求/响应的 Serde 数据结构（影响接口解析）
- `src-tauri/src/api/prompt.rs` —— 生成系统提示词：只输出最终译文、禁止解释和思考标签、保持格式，并处理目标语言为 `auto` 时按默认互译语言对选择方向（关联 FLOW_ID：`TRANSLATE_001`）
- `src-tauri/src/api/sse_parser.rs` —— 按空行分离 SSE 事件，解析 `data:` 行与 `[DONE]`，提取 `choices[].delta.content`，含解析测试（关联 FLOW_ID：`TRANSLATE_001`）
- `src-tauri/src/api/stream_event.rs` —— 发射事件 `translation-stream`，payload 为 `requestId`、`delta`、`done`（关联 FLOW_ID：`TRANSLATE_001`）
- `src-tauri/src/api/thinking_filter.rs` —— 删除 `<think>...</think>`、未闭合思考和孤立闭合标签，并含测试（影响输出清理）
