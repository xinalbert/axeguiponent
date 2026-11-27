---
name: axeguiponent-component
description: 为 axeguiponent 新增或扩展 egui 组件，设计公开 API、状态、事件、稳定 ID、样式和渲染扩展点。适用于标签栏、命令面板、状态栏及新增组合组件。
---

# 组件开发

先读[架构](../../../docs/architecture.md)和目标组件，核对 [公开导出](../../../src/lib.rs) 以及现有调用如何提供数据和消费事件。

1. 在宿主已有的数据模型上设计输入。简单控件可实现 `egui::Widget`。组合组件用 `show(&mut Ui, ...)`，浮层才需要 `Context`。输出可用 `Response`、具体事件，或在两者都需要时用 `InnerResponse<T>`。
2. 区分当前帧的 builder 配置、可重置的跨帧交互 `State` 和宿主业务状态。只需要组件内部读写的短期缓存可以用 egui Memory，例如标签栏记录上一帧的选中项以调整滚动位置。
3. 按组件实例、条目和子控件派生 ID。在 egui 0.37 中，布局内可用 `ui.make_persistent_id(salt)`，需要全局实例 ID 时可用 `Id::unique(...)`。条目 ID 来自宿主的稳定键。重排事件传递源 ID 和目标位置对应的 ID。
4. 按实际需求扩展。纯配置用 builder 或局部样式，动态内容用借用数据或渲染闭包。过滤、排序及命令执行留给宿主。渲染闭包可能在多个布局 pass 调用，业务副作用放在事件处理处。
5. 核对兼容性。新增预期会扩展的配置结构体优先提供构造器和私有字段。准备扩展的事件枚举可在引入时标记 `#[non_exhaustive]`。给现有公开结构体增加字段、给现有事件枚举增加变体或补加 `#[non_exhaustive]`，都要同时检查已有构造与模式匹配。

命令面板先处理本次输入，再让宿主生成有序候选，最后解析提交目标。长列表先限制可见区内的绘制范围，并单独检查数据准备开销。涉及交互的改动按[验证技能](../axeguiponent-verification/SKILL.md)复核。

接入第三方 crate 时先查[组件目录](../../../docs/benchmark-grounded-method-research/egui-components/report.md)。确认发布版本与当前 egui 使用同一 minor，再按已有的 `integrations` 模块提供可选 feature。通用外观和行为留在本库，上游的特定渲染与布局能力可经模块内的 `upstream` 使用。
