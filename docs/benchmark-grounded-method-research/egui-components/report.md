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

下表 11 个候选在临时 crate 中，与本库现有五项集成一起通过了 macOS 上的 Rust 1.95.0 `cargo check`。依赖图只有 egui 0.37.0。Markdown、文件选择器和日志候选关闭了默认 feature，Markdown 仍可调用文本渲染 API。验证覆盖编译与类型兼容性，实际交互、平台差异和性能需在接入时验证。

| 用途 | 已编译候选和许可证 | 建议的接入边界 |
| --- | --- | --- |
| Markdown 预览 | [egui_commonmark 0.26.0](https://docs.rs/crate/egui_commonmark/0.26.0)，MIT 或 Apache-2.0 | 优先加。覆盖 README、报告和帮助页。由宿主持有缓存，先提供纯文本预览，按需求启用图片和搜索。 |
| 文件选择 | [egui-file-dialog 0.16.0](https://docs.rs/crate/egui-file-dialog/0.16.0)，MIT | 优先加。提供打开文件、选目录和保存路径操作，与文件树、通知组成导入导出流程。应用处理选择结果和实际文件读写。 |
| 表单校验 | [egui_form 0.11.0](https://docs.rs/crate/egui_form/0.11.0)，MIT | 有设置页或参数表单时加入。先提供错误显示与提交样例，业务规则由调用方定义。 |
| 工作区停靠 | [egui_dock 0.22.0](https://docs.rs/crate/egui_dock/0.22.0)，MIT。 [egui_tiles 0.18.0](https://docs.rs/crate/egui_tiles/0.18.0)，MIT 或 Apache-2.0 | 编辑器风格的分屏和浮动标签优先试 dock。网格和自定义窗格行为可评估 tiles。先明确宿主的窗格 ID 和布局保存方式。 |
| 日志与不等高列表 | [egui_logger 0.13.1](https://docs.rs/crate/egui_logger/0.13.1)、[egui_virtual_list 0.13.0](https://docs.rs/crate/egui_virtual_list/0.13.0)，MIT | 任务日志可先用宿主提供记录的等高日志面板，确有换行和混合行高时再引入 virtual list。logger 的初始化由宿主控制，因为它注册进程级日志器。 |
| 响应式布局 | [egui_flex 0.9.0](https://docs.rs/crate/egui_flex/0.9.0)、[egui_taffy 0.16.0](https://docs.rs/crate/egui_taffy/0.16.0)，MIT | 可在工具栏或仪表盘示例先验证。简单行列和换行可试 flex，需要网格时可试 taffy。 |
| 拖拽排序 | [egui_dnd 0.18.0](https://docs.rs/crate/egui_dnd/0.18.0)，MIT | 优先验证标签或列表的重排。事件携带稳定 ID，宿主更新顺序。 |
| 图标 | [egui_material_icons 0.9.0](https://docs.rs/crate/egui_material_icons/0.9.0)，MIT | 可用于统一文件树、标签栏和通知图标。宿主按需注册图标字体并保留现有字体配置。 |

主题可参考 `egui-shadcn 0.5.0` 和 `catppuccin-egui 5.7.0`，两者当前发布版对 egui 的适配到 0.33。`modern-egui 0.2.3` 依赖 egui 0.36，`egui-data-table 0.11.0` 依赖 egui 0.35。确认弹窗和双端范围滑块可直接用 egui 0.37 自带的 `Modal` 和 `RangeSlider`。 [egui 0.37 发布说明](https://github.com/emilk/egui/releases/tag/0.37.0) · [来源记录](source-tracking.md)

## 新增接入约定

1. 核对发布包的 egui 版本范围、最低 Rust 版本、默认 feature 和许可证。用 `cargo tree -d` 检查重复的 egui 系列版本。
2. 需求可用完整的上游 API 满足时，记录版本和可运行示例即可。多处调用需要共同的外观或状态约定时，增加一层本库的组件 API，并保留原始入口。
3. 使用 Cargo 可选依赖。若某项确实需要修改上游行为，优先贡献上游。需要维护分支或纳入源码时，记录原仓库、版本或提交、改动和更新方式，并保留适用的著作权及许可文件。
4. 展示程序加入真实调用样例，CI 同时验证默认功能和所有可选功能。 [Cargo Features](https://doc.rust-lang.org/cargo/reference/features.html)
