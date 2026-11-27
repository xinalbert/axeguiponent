use std::sync::LazyLock;

use axeguiponent::integrations::{
    json::JsonInspector,
    plot::{chart, upstream::Line},
    table::{DataTable, TableColumn},
    toast::{ToastKind, Toasts, notification, notification_stack},
    tree::{Action, FileNode, FileTree, TreeViewState},
};
use eframe::egui::{self, Color32, Id, Label, RichText, Ui};

static RUN_DATA: LazyLock<serde_json::Value> = LazyLock::new(|| {
    serde_json::json!({
        "project": "Image pipeline",
        "config": {
            "workers": 4,
            "output": { "format": "png", "compress": true }
        },
        "runs": [
            { "id": 1, "stage": "Decode", "status": "complete", "duration_ms": 178 },
            { "id": 2, "stage": "Resize", "status": "complete", "duration_ms": 209 },
            { "id": 3, "stage": "Write", "status": "queued", "duration_ms": null }
        ]
    })
});

pub(crate) struct Integrations {
    selected_run: Option<u64>,
    search: String,
    tree: TreeViewState<&'static str>,
    opened_file: Option<&'static str>,
    toasts: Toasts,
}

impl Default for Integrations {
    fn default() -> Self {
        Self {
            selected_run: None,
            search: String::new(),
            tree: TreeViewState::default(),
            opened_file: None,
            toasts: notification_stack(Id::unique("gallery.notifications")),
        }
    }
}

impl Integrations {
    pub(crate) fn show_table(&mut self, ui: &mut Ui) {
        ui.heading("Execution history");
        ui.horizontal(|ui| {
            ui.weak("1,200 runs");
            if let Some(run) = self.selected_run {
                ui.label(format!("Selected run {run:04}"));
            }
        });
        ui.add_space(8.0);
        let id = Id::unique("gallery.runs");
        DataTable::new(
            id,
            1200,
            [
                TableColumn::new("Run", 110.0),
                TableColumn::new("Stage", 180.0),
                TableColumn::new("Duration", 150.0),
                TableColumn::new("Status", 190.0),
            ],
        )
        .sticky_columns(1)
        .show(ui, |ui, cell| {
            let run = cell.row_nr + 1;
            let phase = ["Decode", "Resize", "Write"][cell.row_nr as usize % 3];
            match cell.col_nr {
                0 => {
                    if ui
                        .selectable_label(self.selected_run == Some(run), format!("#{run:04}"))
                        .clicked()
                    {
                        self.selected_run = Some(run);
                    }
                }
                1 => {
                    ui.label(phase);
                }
                2 => {
                    let ms = 135 + (cell.row_nr * 43) % 420;
                    ui.add(Label::new(format!("{ms} ms")).truncate());
                }
                3 => {
                    let label = if run.is_multiple_of(9) {
                        RichText::new("Queued").color(ui.visuals().warn_fg_color)
                    } else {
                        RichText::new("Complete").color(ui.visuals().text_color())
                    };
                    ui.add(Label::new(label).truncate());
                }
                _ => {}
            }
        });
    }

    pub(crate) fn show_plot(&self, ui: &mut Ui) {
        ui.heading("Workflow duration");
        ui.weak("Drag to pan, pinch to zoom, or select a series in the legend.");
        ui.add_space(8.0);
        let series = [
            ("Decode", [178, 194, 161, 207, 192, 173, 206, 193]),
            ("Resize", [209, 241, 216, 262, 248, 228, 265, 242]),
        ];
        let second_color = if ui.visuals().dark_mode {
            Color32::from_rgb(250, 181, 92)
        } else {
            Color32::from_rgb(155, 89, 0)
        };
        let colors = [ui.visuals().hyperlink_color, second_color];
        chart(Id::unique("gallery.duration"))
            .height(ui.available_height().clamp(145.0, 420.0))
            .x_axis_label("Run")
            .y_axis_label("Duration (ms)")
            .show(ui, |plot| {
                for ((name, durations), color) in series.into_iter().zip(colors) {
                    let points: Vec<_> = durations
                        .into_iter()
                        .enumerate()
                        .map(|(index, ms)| [(index + 1) as f64, f64::from(ms)])
                        .collect();
                    plot.line(Line::new(name, points).color(color).width(2.0));
                }
            });
    }

    pub(crate) fn show_json(&mut self, ui: &mut Ui) {
        ui.heading("Run configuration");
        ui.add_space(8.0);
        JsonInspector::new(Id::unique("gallery.config")).show(ui, &*RUN_DATA, &mut self.search);
    }

    pub(crate) fn show_tree(&mut self, ui: &mut Ui) {
        ui.heading("Project files");
        if let Some(path) = self.opened_file {
            ui.label(format!("Opened {path}"));
        } else {
            ui.weak("Press Enter or double-click a file to open it.");
        }
        ui.separator();
        let sources = [
            FileNode::file("src/main.rs", "main.rs"),
            FileNode::file("src/pipeline.rs", "pipeline.rs"),
        ];
        let tests = [
            FileNode::file("tests/pipeline.rs", "pipeline.rs"),
            FileNode::file("tests/fixtures.json", "fixtures.json"),
        ];
        let nodes = [
            FileNode::directory("src", "src", &sources).initially_open(true),
            FileNode::directory("tests", "tests", &tests),
            FileNode::file("Cargo.toml", "Cargo.toml"),
            FileNode::file("README.md", "README.md"),
        ];
        let actions = FileTree::new(Id::unique("gallery.files"))
            .show(ui, &mut self.tree, &nodes)
            .inner;
        for action in actions {
            if let Action::Activate(activation) = action
                && let Some(path) = activation.selected.first()
            {
                self.opened_file = Some(path);
            }
        }
    }

    pub(crate) fn show_toast_demo(&mut self, ui: &mut Ui) {
        ui.heading("Notifications");
        ui.weak("Choose a severity to preview a notification.");
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (kind, label, message) in [
                (
                    ToastKind::Info,
                    "Information",
                    "Checking for changes in the workspace.",
                ),
                (
                    ToastKind::Success,
                    "Success",
                    "Output was saved to the exports folder.",
                ),
                (
                    ToastKind::Warning,
                    "Warning",
                    "Two files could not be read and were skipped.",
                ),
                (
                    ToastKind::Error,
                    "Error",
                    "The export folder could not be opened.",
                ),
            ] {
                if ui.button(label).clicked() {
                    self.toasts.add(notification(kind, message));
                }
            }
        });
    }

    pub(crate) fn show_notifications(&mut self, ui: &mut Ui) {
        self.toasts.show(ui);
    }
}

pub(crate) fn configure_theme(ctx: &egui::Context) {
    let mut light = egui::Visuals::light();
    light.panel_fill = Color32::from_rgb(250, 251, 253);
    light.faint_bg_color = Color32::from_rgb(237, 241, 248);
    light.widgets.noninteractive.weak_bg_fill = Color32::from_rgb(227, 234, 245);
    light.hyperlink_color = Color32::from_rgb(34, 90, 170);

    let mut dark = egui::Visuals::dark();
    dark.panel_fill = Color32::from_rgb(24, 28, 37);
    dark.faint_bg_color = Color32::from_rgb(33, 39, 51);
    dark.widgets.noninteractive.weak_bg_fill = Color32::from_rgb(44, 52, 67);
    dark.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(210, 220, 235);
    dark.hyperlink_color = Color32::from_rgb(132, 178, 255);

    ctx.set_visuals_of(egui::Theme::Light, light);
    ctx.set_visuals_of(egui::Theme::Dark, dark);
}
