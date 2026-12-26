# 代码详细索引：src/styles

覆盖范围：`src/styles/` 下全部 9 个样式文件。上级：[代码详细索引：src](../INDEX.md)。

- `src/styles/app.css` —— 样式统一入口，按 base → layout → buttons → forms → translation → settings → feedback → history 顺序导入（影响全部样式加载）
- `src/styles/base.css` —— 根字体/配色、盒模型重置、视口高度与滚动边界以及控件继承设置（影响全局视觉基线）
- `src/styles/layout.css` —— 应用外壳填满主窗口、窗口头部、导航和面板弹性布局，设置/历史页在面板内滚动（影响整体布局）
- `src/styles/buttons.css` —— 按钮、禁用/激活/按压状态与操作按钮行（影响按钮视觉与反馈）
- `src/styles/forms.css` —— 输入框、文本域、下拉框基础样式（影响表单视觉）
- `src/styles/translation.css` —— 语言选择栏、交换按钮和旧预设行样式；翻译页文本域共享剩余高度、关闭手动缩放（影响翻译页视觉）
- `src/styles/settings.css` —— 设置页标题、字段布局、快捷键录制高亮、复选框、启动选项说明和缩进（影响设置页视觉）
- `src/styles/feedback.css` —— 错误文本、保存状态和空状态提示颜色（影响反馈视觉）
- `src/styles/history.css` —— 历史列表、条目、元信息、原文/译文和操作按钮样式（影响历史页视觉）
