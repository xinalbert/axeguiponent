# axeguiponent

可复用的 egui 桌面组件库，提供标签栏、命令面板和状态栏。使用 egui 0.37，最低 Rust 版本为 1.95。

## 接入

使用 egui 0.37 的应用可以添加 Cargo 路径依赖。下面的示例假定两个仓库相邻。

```toml
[dependencies]
axeguiponent = { path = "../axeguiponent" }
egui = "0.37"
```

```rust
use axeguiponent::{TabBar, TabBarEvent, TabItem};
use egui::{Id, Ui};

fn show_tabs(ui: &mut Ui) -> Option<TabBarEvent<u32>> {
    let tabs = [
        TabItem { id: 10, label: "Notes", dirty: false },
        TabItem { id: 20, label: "Draft", dirty: true },
    ];
    TabBar::new(Id::unique("workspace-tabs")).show(ui, &tabs, Some(10))
}
```

命令面板由应用在打开时创建 `CommandPaletteState`，调用 `request_focus()`，并通过 `show` 的回调提供有序候选。状态栏的左右两组项目可混用 `StatusItem::text` 和 `StatusItem::button`。

## 运行展示和测试

```sh
cargo run --locked -p axeguiponent-gallery
cargo test --locked
```

展示程序支持新增和关闭标签，以及通过底部按钮或 `Ctrl+K`（macOS 为 `⌘K`）打开命令面板。可以在命令面板中添加标签和切换浅色或深色主题。`cargo test` 默认运行组件库的无窗口测试。

组件接口和扩展规则见[架构](docs/architecture.md)。仓库级协作指引、项目技能和完整验证命令见 [AGENTS.md](AGENTS.md)。
