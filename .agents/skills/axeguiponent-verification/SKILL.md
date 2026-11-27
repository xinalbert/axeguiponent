---
name: axeguiponent-verification
description: 验证 axeguiponent 的键盘、焦点、指针、组件多实例和真实宿主接入。适用于交互回归排查、axtext 接入、组件展示检查及 Rust 或 egui 版本升级。
---

# 组件验证

## 帧内交互

- 从 [tests/interaction.rs](../../../tests/interaction.rs) 复用 `Context::run_ui` 和输入构造方式。安排一帧完成布局和焦点，再注入键盘或指针输入。点击用按下和释放，目标坐标由控件的 `Response` 推导，适用于会随布局变化的位置。
- 标签栏检查关闭事件中的稳定 ID。命令面板检查同一帧的文本输入和提交、两个实例只有聚焦者处理按键、分页与取消。状态栏区分静态项和可点击项。修改键盘处理时，检查 Enter、Esc、修改键和输入法组合与宿主快捷键的关系。
- 对自绘和纯图标交互检查可访问名称、角色及选中状态。需要验证屏幕阅读器使用的语义树时，使用与 egui 版本匹配的 `egui_kittest`。需要验证外观或输入法时，运行[展示程序](../../../examples/gallery/Cargo.toml)或相关宿主。

## 接入和兼容性

- 优先用 `cargo test --locked` 验证库，再按 [AGENTS.md](../../../AGENTS.md) 运行受影响的格式、Clippy 和最低 Rust 版本检查。触及宿主契约且相邻 axtext 可用时，检查其消费事件、更新数据和恢复焦点的路径，并运行对应宿主测试。
- 更新 egui 家族依赖时，在库和宿主检查锁文件及 `cargo tree -d`。跨版本的 `egui::Ui`、`Context` 或 `Id` 属于不同 Rust 类型。依赖升级后用最低 Rust 版本重跑库测试。
- 有桌面会话时，用 `cargo run --locked -p axeguiponent-gallery` 检查受影响的行为，覆盖任务涉及的窄窗口、主题、焦点或键盘操作。记录实际运行的测试和平台。
