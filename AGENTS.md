# axeguiponent

这是 egui 桌面组件库。库的公开入口是 [src/lib.rs](src/lib.rs)，axtext 是第一个接入方。egui 版本和最低 Rust 版本以 [Cargo.toml](Cargo.toml) 为准。

## 组件边界

- 组件接收展示数据并返回界面响应或类型化动作。文档、工作区、命令执行和全局快捷键由宿主持有。交互方式和状态归属见[架构](docs/architecture.md)。
- 对跨帧交互使用稳定的实例 ID 和条目 ID。列表改名、重排或出现重复标题时，焦点、选择和返回动作仍须指向原对象。
- 样式默认继承 egui 主题，组件实例可局部覆盖。组合组件由宿主提供布局位置。
- 库默认只依赖 egui。第三方组件各用独立 Cargo feature，并记录上游版本、许可证和示例。展示程序在 [examples/gallery](examples/gallery/Cargo.toml) 中接入 eframe。参见[第三方组件目录](docs/benchmark-grounded-method-research/egui-components/report.md)。
- 变更公开签名、结构体字段或事件变体时，查看现有调用，包括可用时相邻的 `../axtext`。在相关测试中覆盖会受影响的行为。

## 项目技能

- 新增组件、扩展接口或调整状态与样式时，使用 [axeguiponent-component](.agents/skills/axeguiponent-component/SKILL.md)。
- 修改焦点、键盘、指针行为，或验证宿主接入与版本升级时，使用 [axeguiponent-verification](.agents/skills/axeguiponent-verification/SKILL.md)。

## 验证

- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings`
- `cargo test --locked` 和 `cargo +1.95.0 test --locked`
- `cargo test --locked --workspace --all-features` 和 `cargo +1.95.0 test --locked -p axeguiponent --all-features`
- `cargo run --locked -p axeguiponent-gallery` 用于桌面交互检查。

查找当前任务和模块位置时，查看[实施记录](docs/project-implementation-tracker/current.md)和[项目地图](docs/project-implementation-tracker/project-map.md)。
