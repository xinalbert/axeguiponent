//! A file explorer over caller-owned data, powered by egui_ltreeview.

use egui::{Id, InnerResponse, Label, ScrollArea, Sense, Stroke, StrokeKind, Ui, vec2};

pub use egui_ltreeview as upstream;
pub use upstream::{Action, TreeViewState};
use upstream::{IndentHintStyle, NodeBuilder, NodeId, RowLayout, TreeView, TreeViewBuilder};

/// A file or folder with a caller-owned ID, display name, and optional children.
pub struct FileNode<'a, T> {
    id: T,
    name: &'a str,
    children: Option<&'a [FileNode<'a, T>]>,
    initially_open: bool,
}

impl<'a, T> FileNode<'a, T> {
    /// Create a file that the tree can activate with Enter or double click.
    pub fn file(id: T, name: &'a str) -> Self {
        Self {
            id,
            name,
            children: None,
            initially_open: false,
        }
    }

    /// Create a folder. Its children are shown when it is expanded.
    pub fn directory(id: T, name: &'a str, children: &'a [Self]) -> Self {
        Self {
            id,
            name,
            children: Some(children),
            initially_open: false,
        }
    }

    /// Choose the initial expansion of a folder, before the tree has stored its openness.
    pub fn initially_open(mut self, open: bool) -> Self {
        self.initially_open = open;
        self
    }
}

/// A scrollable file tree with themed icons and keyboard navigation.
///
/// The caller supplies the node hierarchy and handles file operations in response to actions.
pub struct FileTree {
    id: Id,
    multi_select: bool,
}

impl FileTree {
    /// Use a distinct, stable ID for each tree and give it its own state.
    pub fn new(id: Id) -> Self {
        Self {
            id,
            multi_select: false,
        }
    }

    /// Enable multiple selection with Shift and the platform command modifier.
    pub fn multi_select(mut self, enable: bool) -> Self {
        self.multi_select = enable;
        self
    }

    /// Render the supplied hierarchy and return selection and activation actions.
    ///
    /// Node IDs must be unique within the tree and stable across renames and reorderings.
    /// Reuse `state` across frames to preserve selection and expansion.
    pub fn show<T: NodeId>(
        self,
        ui: &mut Ui,
        state: &mut TreeViewState<T>,
        nodes: &[FileNode<'_, T>],
    ) -> InnerResponse<Vec<Action<T>>> {
        ScrollArea::vertical()
            .id_salt(self.id.with("scroll"))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (response, actions) = TreeView::new(self.id)
                    .allow_multi_selection(self.multi_select)
                    .allow_drag_and_drop(false)
                    .fill_available_height(false)
                    .override_striped(Some(false))
                    .row_layout(RowLayout::AlignedIconsAndLabels)
                    .indent_hint_style(IndentHintStyle::Line)
                    .node_element_gap(4.0)
                    .show_state(ui, state, |builder| show_nodes(builder, nodes));
                InnerResponse::new(actions, response)
            })
            .inner
    }
}

fn show_nodes<T: NodeId>(builder: &mut TreeViewBuilder<'_, T>, nodes: &[FileNode<'_, T>]) {
    for item in nodes {
        let is_dir = item.children.is_some();
        let node = if is_dir {
            NodeBuilder::dir(item.id.clone()).default_open(item.initially_open)
        } else {
            NodeBuilder::leaf(item.id.clone())
        };
        let open = builder.node(
            node.activatable(!is_dir)
                .icon(|ui| node_icon(ui, is_dir))
                .label_ui(|ui| {
                    ui.add(Label::new(item.name).selectable(false).truncate())
                        .on_hover_text(item.name);
                }),
        );
        if let Some(children) = item.children {
            if open {
                show_nodes(builder, children);
            }
            builder.close_dir();
        }
    }
}

fn node_icon(ui: &mut Ui, is_dir: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
    let color = if is_dir {
        ui.visuals().hyperlink_color
    } else {
        ui.visuals().weak_text_color()
    };
    let stroke = Stroke::new(1.0, color);
    let painter = ui.painter();
    if is_dir {
        let folder = rect
            .with_min_y(rect.top() + 4.0)
            .with_max_y(rect.bottom() - 2.0);
        painter.rect_stroke(folder, 2.0, stroke, StrokeKind::Inside);
        painter.line_segment(
            [folder.left_top(), folder.left_top() + vec2(2.0, -2.0)],
            stroke,
        );
        painter.line_segment(
            [
                folder.left_top() + vec2(2.0, -2.0),
                folder.left_top() + vec2(6.0, -2.0),
            ],
            stroke,
        );
    } else {
        let page = rect.shrink2(vec2(3.0, 1.0));
        painter.rect_stroke(page, 1.0, stroke, StrokeKind::Inside);
        painter.hline(
            page.left() + 2.0..=page.right() - 2.0,
            page.center().y,
            stroke,
        );
    }
}
