//! A searchable JSON inspector on top of egui_json_tree.

use egui::{Id, ScrollArea, TextEdit, Ui};

pub use egui_json_tree as upstream;
use upstream::{DefaultExpand, JsonTree, JsonTreeResponse, JsonTreeStyle, value::ToJsonTreeValue};

/// A scrollable JSON tree with a search field that expands and highlights matches.
pub struct JsonInspector {
    id: Id,
    initial_depth: u8,
    style: Option<JsonTreeStyle>,
}

impl JsonInspector {
    /// Use a distinct, stable ID for each inspector.
    pub fn new(id: Id) -> Self {
        Self {
            id,
            initial_depth: 1,
            style: None,
        }
    }

    /// Set the default expansion depth when the search is empty. Zero shows the root's children.
    pub fn initial_depth(mut self, depth: u8) -> Self {
        self.initial_depth = depth;
        self
    }

    /// Override the tree appearance. The default follows the active egui theme.
    pub fn style(mut self, style: JsonTreeStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Borrow the document and update the caller's search text.
    ///
    /// The document can be a `serde_json::Value` or another upstream `ToJsonTreeValue`.
    /// The inspector uses the remaining vertical space for the tree.
    pub fn show<T: ToJsonTreeValue>(
        self,
        ui: &mut Ui,
        value: &T,
        search: &mut String,
    ) -> JsonTreeResponse {
        ui.horizontal(|ui| {
            let label = ui.label("Find");
            let clear_width = ui.spacing().interact_size.x.max(48.0);
            let search_width = (ui.available_width() - clear_width - ui.spacing().item_spacing.x)
                .clamp(0.0, 280.0);
            ui.add(
                TextEdit::singleline(search)
                    .id(self.id.with("search"))
                    .desired_width(search_width)
                    .hint_text("Keys or values"),
            )
            .labelled_by(label.id);
            if ui
                .add_enabled(
                    !search.is_empty(),
                    egui::Button::new("Clear").min_size(egui::vec2(clear_width, 0.0)),
                )
                .clicked()
            {
                search.clear();
            }
        });
        ui.separator();

        let query = search.trim();
        let expand = if query.is_empty() {
            DefaultExpand::ToLevel(self.initial_depth)
        } else {
            DefaultExpand::SearchResults(query)
        };
        let style = self
            .style
            .unwrap_or_else(|| JsonTreeStyle::new().abbreviate_root(true));
        ScrollArea::vertical()
            .id_salt(self.id.with("scroll"))
            .show(ui, |ui| {
                JsonTree::new(self.id.with("tree"), value)
                    .style(style)
                    .default_expand(expand)
                    .show(ui)
            })
            .inner
    }
}
