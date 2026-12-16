# 代码详细索引：src/frontend

覆盖范围：`src/frontend/` 下当前全部源码。上级：[代码详细索引：src](../INDEX.md)。

## 入口文件

- `src/frontend/App.svelte` —— 应用外壳，挂载生命周期组件、顶部导航与当前视图（影响整体布局与页面切换；关联 FLOW_ID：`NAV_001`）
- `src/frontend/main.ts` —— 浏览器/WebView 挂载入口，引入 `src/styles/app.css`（影响前端启动与全局样式加载）

## 子目录

- `src/frontend/components/` —— 翻译、历史、设置界面组件与按钮/输入控件（影响全部界面和交互；详见 [代码详细索引](components/INDEX.md)）
- `src/frontend/services/` —— Tauri invoke/event 封装与翻译执行、复制、设置应用等前端服务（影响前后端边界与交互流程；详见 [代码详细索引](services/INDEX.md)）
- `src/frontend/stores/` —— Svelte store 及设置/历史的加载、保存、清空动作（影响前端状态和数据同步；详见 [代码详细索引](stores/INDEX.md)）
- `src/frontend/types/` —— 设置、翻译、历史、模型与语言选项的 TypeScript 定义（影响类型约束和静态选项；详见 [代码详细索引](types/INDEX.md)）
- `src/frontend/utils/` —— 错误消息归一化、快捷键格式化与时间显示函数（影响通用交互与错误反馈；详见 [代码详细索引](utils/INDEX.md)）
