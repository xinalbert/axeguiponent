//! Resizable, virtualized tables with a themed header and optional row striping.

use egui::{Frame, Id, Label, Margin, Response, RichText, TextStyle, Ui, WidgetText};

pub use egui_table as upstream;
pub use upstream::{CellInfo, Column};
use upstream::{HeaderCellInfo, HeaderRow, Table, TableDelegate, TableState};

/// A display label and upstream sizing options for a table column.
pub struct TableColumn {
    title: WidgetText,
    column: Column,
}

impl TableColumn {
    /// Create a resizable column with the given initial width in egui points.
    pub fn new(title: impl Into<WidgetText>, width: f32) -> Self {
        Self::with_column(title, Column::new(width))
    }

    /// Use upstream options such as a stable column ID, width range, or fixed width.
    pub fn with_column(title: impl Into<WidgetText>, column: Column) -> Self {
        Self {
            title: title.into(),
            column,
        }
    }
}

/// A table with a fixed header, resizable columns, and lazy cell rendering.
pub struct DataTable {
    id: Id,
    row_count: u64,
    columns: Vec<TableColumn>,
    sticky_columns: usize,
    striped: bool,
}

impl DataTable {
    /// Construct a table. Use a distinct, stable ID for each instance.
    pub fn new(id: Id, row_count: u64, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        Self {
            id,
            row_count,
            columns: columns.into_iter().collect(),
            sticky_columns: 0,
            striped: true,
        }
    }

    /// Keep this many leading columns visible when scrolling horizontally.
    pub fn sticky_columns(mut self, columns: usize) -> Self {
        self.sticky_columns = columns;
        self
    }

    /// Control alternating row backgrounds.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Fill the available space and call `cell` for cells needed in this layout pass.
    ///
    /// `row_nr` and `col_nr` index the caller's current data. If a cell needs to
    /// keep egui state through reordering, scope its controls with
    /// `UiBuilder::id(info.table_id.with((row_key, column_key)))`.
    pub fn show(self, ui: &mut Ui, cell: impl FnMut(&mut Ui, &CellInfo)) -> Response {
        let sticky_columns = self.sticky_columns.min(self.columns.len());
        let (titles, columns): (Vec<_>, Vec<_>) = self
            .columns
            .into_iter()
            .map(|column| (column.title, column.column))
            .unzip();
        let row_height =
            (ui.text_style_height(&TextStyle::Body) + 10.0).max(ui.spacing().interact_size.y);
        let mut delegate = StyledCells {
            titles,
            row_height,
            striped: self.striped,
            cell,
        };
        let table = Table::new()
            .id_salt(self.id)
            .num_rows(self.row_count)
            .columns(columns)
            .headers([HeaderRow::new(row_height + 4.0)])
            .num_sticky_cols(sticky_columns);
        let id = table.get_id(ui);
        if TableState::load(ui.ctx(), id).is_none() {
            // The upstream first pass measures all columns. Start with the widths
            // supplied by the caller, since truncated cells cannot measure them.
            TableState::default().store(ui.ctx(), id);
        }
        table.show(ui, &mut delegate)
    }
}

struct StyledCells<F> {
    titles: Vec<WidgetText>,
    row_height: f32,
    striped: bool,
    cell: F,
}

impl<F: FnMut(&mut Ui, &CellInfo)> TableDelegate for StyledCells<F> {
    fn header_cell_ui(&mut self, ui: &mut Ui, cell: &HeaderCellInfo) {
        let fill = ui.visuals().widgets.noninteractive.weak_bg_fill;
        ui.painter().rect_filled(ui.max_rect(), 0.0, fill);
        let title = self.titles[cell.col_range.start].clone();
        Frame::new()
            .inner_margin(Margin::symmetric(10, 0))
            .show(ui, |ui| {
                let title = match title {
                    WidgetText::Text(text) => RichText::new(text).strong().into(),
                    other => other,
                };
                let label = Label::new(title);
                if ui.is_sizing_pass() {
                    ui.add(label.extend());
                } else {
                    ui.add(label.truncate());
                }
            });
    }

    fn row_ui(&mut self, ui: &mut Ui, row_nr: u64) {
        if self.striped && !row_nr.is_multiple_of(2) {
            ui.painter()
                .rect_filled(ui.max_rect(), 0.0, ui.visuals().faint_bg_color);
        }
    }

    fn cell_ui(&mut self, ui: &mut Ui, info: &CellInfo) {
        Frame::new()
            .inner_margin(Margin::symmetric(10, 0))
            .show(ui, |ui| (self.cell)(ui, info));
    }

    fn default_row_height(&self) -> f32 {
        self.row_height
    }
}
