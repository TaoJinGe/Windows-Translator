# 技术设计导航

技术设计记录实现原理、数据契约和当前约束。

- [架构与运行机制](architecture.md) —— 技术栈、前后端边界、启动链路、模块职责和构建方式
- [数据与接口](data-and-interfaces.md) —— 本地文件、设置模型、Tauri 命令/事件和外部 API 契约
- [软件更新检查与发布](software-update.md) —— 安装版、官方 Updater、更新签名与本地发布流程
- [Windows 安装器与自定义 NSIS 模板](installer.md) —— 所有用户安装、默认目录、盘符下拉选择、语言选择页与旧安装清理
- [已知实现差异与待确认事项](known-constraints.md) —— 当前代码中可核实但需后续决策或修复的问题
