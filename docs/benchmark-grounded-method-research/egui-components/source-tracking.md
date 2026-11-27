# 来源记录

核对日期为 2026-11-27。依赖范围以 crates.io 索引的正常依赖为准。表内相同日期统一省略。

| 来源 | 类型 | 检索位置 | 处理状态和理由 | 证据用途 |
| --- | --- | --- | --- | --- |
| [egui Wiki](https://github.com/emilk/egui/wiki/3rd-party-egui-crates) | 社区目录 | Wiki 原文 | 纳入，用于发现候选 | 组件类别、项目入口 |
| [crates.io](https://crates.io/) | 包索引 | `index.crates.io` 与 `cargo info <crate>@<version>` | 纳入，核对发布元数据 | egui 版本范围、已声明的 MSRV、许可证 |
| [egui_table](https://docs.rs/egui_table/0.11.0/egui_table/) 和 [Rerun 仓库](https://github.com/rerun-io/egui_crates) | API 与源码 | `Table`、`Column`、`TableDelegate` | 已接入 | 虚拟化、固定列、单元格回调 |
| [egui_plot](https://docs.rs/egui_plot/0.38.0/egui_plot/) | API 与源码 | `Plot`、`Legend`、`PlotUi` | 已接入 | 主题、交互与系列扩展 |
| [egui_json_tree](https://docs.rs/egui_json_tree/0.18.0/egui_json_tree/) | API 与源码 | `DefaultExpand`、`JsonTreeStyle`、`ToJsonTreeValue` | 已接入 | 路径展开、搜索高亮、定制渲染 |
| [egui_dock](https://docs.rs/crate/egui_dock/0.22.0) 和 [egui_tiles](https://docs.rs/crate/egui_tiles/0.18.0) | 包资料 | crates.io 元数据、`TabViewer`、`Behavior` | 保留候选，需结合宿主窗格模型 | 停靠和分屏边界 |
| [egui_ltreeview](https://docs.rs/crate/egui_ltreeview/0.10.0) | API 与源码 | `TreeViewState`、`NodeBuilder`、`Action` | 已接入，来自补充检索 | 文件树、稳定节点 ID 和打开动作 |
| [egui_commonmark](https://docs.rs/crate/egui_commonmark/0.26.0)、[egui-file-dialog](https://docs.rs/crate/egui-file-dialog/0.16.0)、[egui_virtual_list](https://docs.rs/crate/egui_virtual_list/0.13.0) | 包资料 | Cargo 元数据 | 保留候选，依宿主需求接入 | Markdown、文件选择、不等高列表 |
| [egui-toast](https://docs.rs/crate/egui-toast/0.23.0) 和 [egui-notify](https://docs.rs/crate/egui-notify/0.24.0) | 包资料与源码 | `Toasts`、`ToastOptions`、Cargo 元数据 | 已接入 egui-toast，选择了其自定义渲染 API | 通知队列、生命周期、悬停暂停和渲染 |
| [egui-shadcn](https://docs.rs/crate/egui-shadcn/0.5.0) 和 [catppuccin-egui](https://docs.rs/crate/catppuccin-egui/5.7.0) | 包资料 | 正常依赖与适配 feature | 本轮排除直接依赖，上一代 egui 类型不兼容 | 版本限制与视觉参考 |
| [egui_dnd](https://docs.rs/crate/egui_dnd/0.18.0)、[egui_code_editor](https://docs.rs/crate/egui_code_editor/0.5.0)、[egui_extras](https://docs.rs/crate/egui_extras/0.37.0) | 包资料 | Cargo 依赖索引 | 核对依赖版本。暂缓拖拽框架和编辑器，表格本轮采用 Wiki 中的 egui_table | egui 0.37 备选 |
| [Cargo Features](https://doc.rust-lang.org/cargo/reference/features.html) | 官方规范 | 可选依赖、feature 合并 | 纳入 | 实现编译期开关与 CI 验证 |
| 公开性能对比 | 检索 | `egui_table egui_plot egui_json_tree performance benchmark` | 未检索到共同数据及协议的对比 | 功能判断采用上游 API 与本地检验 |
| [egui_form](https://docs.rs/crate/egui_form/0.11.0)、[egui_logger](https://docs.rs/crate/egui_logger/0.13.1)、[egui_material_icons](https://docs.rs/crate/egui_material_icons/0.9.0) | 发布包与源码 | Cargo 元数据、`Form::try_submit`、`Builder::init`、`font_insert` | 纳入候选，编译通过 | 表单提交、宿主日志配置和字体注册 |
| [egui_flex](https://docs.rs/crate/egui_flex/0.9.0)、[egui_taffy](https://docs.rs/crate/egui_taffy/0.16.0) | 发布包与 API | Cargo 元数据、上游布局示例 | 纳入候选，编译通过 | 布局与网格 |
| [egui-async](https://docs.rs/crate/egui-async/0.8.0)、[iconflow](https://docs.rs/crate/iconflow/2.1.0) | 发布包与说明 | crates.io 索引、运行时或字体注册说明 | 作为应用层备选，未做本轮编译验证 | Tokio 支持与可选图标包 |
| [modern-egui](https://docs.rs/crate/modern-egui/0.2.3)、[egui-data-table](https://docs.rs/crate/egui-data-table/0.11.0)、[egui_hotkey](https://docs.rs/crate/egui_hotkey/0.2.0) | 发布包 | crates.io 正常依赖，`egui-data-table` 发布包 LICENSE | 暂缓直接接入，分别使用 egui 0.36、0.35 和 0.19 | 版本差距与许可核对 |
| [egui 0.37](https://github.com/emilk/egui/releases/tag/0.37.0) | 上游发布与源码 | `Modal`、`RangeSlider` | 纳入 | 内置组件可覆盖确认框和范围选择 |
| 本地兼容性检查 | 编译验证 | 临时 crate，`cargo +1.95.0 check --locked` 和 `cargo +1.95.0 tree --locked -i egui` | 11 个候选与现有 5 项集成在 macOS 共同编译通过 | 确认同一 egui 类型；交互和性能尚待验证 |
