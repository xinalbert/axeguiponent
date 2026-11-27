# egui 第三方组件目录

筛选以 egui 0.37 和 Rust 1.95 为基线，优先考虑桌面应用常用、支持局部定制、可作为独立 Cargo feature 的组件。核对日期为 2026-11-27。 [egui 社区 Wiki](https://github.com/emilk/egui/wiki/3rd-party-egui-crates) · [来源记录](source-tracking.md)

## 已接入

| Feature | 库入口 | 上游版本 | 默认外观与扩展 |
| --- | --- | --- | --- |
| `table` | `integrations::table::DataTable` | [egui_table 0.11.0](https://docs.rs/crate/egui_table/0.11.0) | 固定表头、主题斑马纹、列宽拖拽、可选固定首列。调用方通过闭包渲染可见单元格，可自行接入排序、选择和上下文菜单。 |
| `plot` | `integrations::plot::chart` | [egui_plot 0.38.0](https://docs.rs/crate/egui_plot/0.38.0) | 紧凑图例、准星、边距和主题配色。返回上游 builder，可继续配置坐标轴、缩放、联动和任意序列类型。 |
| `json` | `integrations::json::JsonInspector` | [egui_json_tree 0.18.0](https://docs.rs/crate/egui_json_tree/0.18.0) | 随主题切换的语法配色、折叠、按键和值搜索并展开匹配路径。调用方持有文档与搜索字符串，可覆盖默认样式。 |
| `tree` | `integrations::tree::FileTree` | [egui_ltreeview 0.10.0](https://docs.rs/crate/egui_ltreeview/0.10.0) | 文件和文件夹图标、缩进线、键盘导航和可选多选。返回稳定节点 ID，展开状态可由宿主管理。 |
| `toast` | `integrations::toast::notification_stack` | [egui-toast 0.23.0](https://docs.rs/crate/egui-toast/0.23.0) | 主题色通知卡片、右下角堆叠、悬停暂停、独立关闭按钮。可用上游 builder 自定义位置或超时。 |

表格、图表和 JSON 查看器声明 `MIT OR Apache-2.0`，文件树和通知声明 MIT。五项均通过 crates.io 依赖引用，并在本库用 Rust 1.95 编译和测试。每个模块的 `upstream` 提供完整上游 API，可用于复杂表头、图表联动、节点拖放或自定义通知渲染。表格的可见范围回归测试验证了按需渲染。选型依据为上游 API 与本地验证。 [来源记录](source-tracking.md)

## 接入示例

```toml
axeguiponent = { path = "../axeguiponent", features = ["table", "plot", "json", "tree", "toast"] }
egui = "0.37"
serde_json = "1" # 用 serde_json 构造 JSON 文档时加入
```

```rust
use axeguiponent::integrations::{
    json::JsonInspector,
    plot::{chart, upstream::Line},
    table::{DataTable, TableColumn},
};
use egui::{Id, Ui};

fn show_results(ui: &mut Ui, names: &[String]) {
    let id = ui.make_persistent_id("pipeline_results");
    DataTable::new(id, names.len() as u64, [
        TableColumn::new("Run", 90.0),
        TableColumn::new("Name", 250.0),
    ])
    .sticky_columns(1)
    .show(ui, |ui, cell| {
        match cell.col_nr {
            0 => ui.label(format!("#{}", cell.row_nr + 1)),
            _ => ui.label(&names[cell.row_nr as usize]),
        };
    });
}

fn show_duration(ui: &mut Ui) {
    chart(ui.make_persistent_id("duration"))
        .x_axis_label("Run")
        .y_axis_label("Duration (ms)")
        .show(ui, |plot| {
            plot.line(Line::new("Decode", vec![[1.0, 178.0], [2.0, 194.0]]));
        });
}

fn show_config(ui: &mut Ui, config: &serde_json::Value, search: &mut String) {
    JsonInspector::new(Id::unique("config_inspector")).show(ui, config, search);
}
```

表格占用父布局的可用空间。将表格、图表或查看器放在独立面板或限定尺寸的 `Ui` 中。每个实例使用独立且稳定的 ID。表格的行号对应当前展示顺序，排序后的业务动作应使用数据本身的 ID。展示程序包含可运行的例子。 [展示源码](../../../examples/gallery/src/integrations.rs)

### 文件树和通知

```rust
use axeguiponent::integrations::{
    toast::{ToastKind, Toasts, notification, notification_stack},
    tree::{Action, FileNode, FileTree, TreeViewState},
};
use egui::{Id, Ui};

fn show_files(ui: &mut Ui, state: &mut TreeViewState<u64>) -> Vec<u64> {
    let files = [FileNode::file(42, "main.rs")];
    let roots = [FileNode::directory(1, "src", &files).initially_open(true)];
    FileTree::new(Id::unique("workspace.files"))
        .show(ui, state, &roots)
        .inner
        .into_iter()
        .filter_map(|action| match action {
            Action::Activate(event) => Some(event.selected),
            _ => None,
        })
        .flatten()
        .collect()
}

fn new_notifications() -> Toasts {
    notification_stack(Id::unique("workspace.notifications"))
}

fn show_notifications(ui: &mut Ui, toasts: &mut Toasts, saved_this_frame: bool) {
    if saved_this_frame {
        toasts.add(notification(ToastKind::Success, "File saved"));
    }
    toasts.show(ui);
}
```

宿主保存每棵树各自的 `TreeViewState`，用节点 ID 查找和打开文件。文件名可重复，改名和移动时保留原 ID。每个通知栈在宿主创建时构造一次，并在每帧渲染一次。普通和成功通知默认 4 秒，警告 7 秒，错误等到手动关闭。后台任务可通过宿主消息队列触发通知。

## 后续候选

表中的版本已经核对对 egui 的正常依赖。MSRV 已声明的候选单独标明，实际接入时再验证构建与交互。

| 用途 | 候选和许可证 | 建议的接入边界 |
| --- | --- | --- |
| 工作区停靠 | [egui_dock 0.22.0](https://docs.rs/crate/egui_dock/0.22.0)，MIT，Rust 1.95。 [egui_tiles 0.18.0](https://docs.rs/crate/egui_tiles/0.18.0)，MIT 或 Apache-2.0，Rust 1.95 | 编辑器式的多窗口停靠先评估 dock。需要自定义窗格行为和网格布局时先评估 tiles。 |
| Markdown | [egui_commonmark 0.26.0](https://docs.rs/crate/egui_commonmark/0.26.0)，MIT 或 Apache-2.0，Rust 1.95 | 可选预览组件，调用方可持有渲染缓存。图片加载和链接打开策略取决于宿主。 |
| 文件选择 | [egui-file-dialog 0.16.0](https://docs.rs/crate/egui-file-dialog/0.16.0)，MIT | 适合需要 egui 内嵌选择器的宿主，返回选择结果供应用处理。 |
| 不等高长列表 | [egui_virtual_list 0.13.0](https://docs.rs/crate/egui_virtual_list/0.13.0)，MIT | 内容行高变化时评估。等高日志可先用 egui 的 `ScrollArea::show_rows`。 |
| 主题 | [egui-shadcn 0.5.0](https://docs.rs/crate/egui-shadcn/0.5.0)、[catppuccin-egui 5.7.0](https://docs.rs/crate/catppuccin-egui/5.7.0) | 前者依赖 egui 0.33，后者的适配最高到 0.33。可参考颜色、间距和控件状态，当前用本库基于 egui `Visuals` 的样式即可。 |

## 新增接入约定

1. 核对发布包的 egui 版本范围、最低 Rust 版本、默认 feature 和许可证。用 `cargo tree -d` 检查重复的 egui 系列版本。
2. 需求可用完整的上游 API 满足时，记录版本和可运行示例即可。多处调用需要共同的外观或状态约定时，增加一层本库的组件 API，并保留原始入口。
3. 使用 Cargo 可选依赖。若某项确实需要修改上游行为，优先贡献上游。需要维护分支或纳入源码时，记录原仓库、版本或提交、改动和更新方式，并保留适用的著作权及许可文件。
4. 展示程序加入真实调用样例，CI 同时验证默认功能和所有可选功能。 [Cargo Features](https://doc.rust-lang.org/cargo/reference/features.html)
