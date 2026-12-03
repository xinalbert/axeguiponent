use axeguiponent::{
    CommandPalette, CommandPaletteEvent, CommandPaletteState, PaletteItem, StatusBar, StatusItem,
    TabBar, TabBarEvent, TabItem,
};
use eframe::egui::{self, Id, Key, KeyboardShortcut, Modifiers, Theme, Ui};

mod integrations;

use integrations::Integrations;

const OPEN_PALETTE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Workbench,
    Table,
    Plot,
    Json,
    Tree,
    Toast,
}

struct Tab {
    id: u32,
    title: String,
    dirty: bool,
}

#[derive(Clone, Copy, Debug, Hash)]
enum Command {
    NewTab,
    LightTheme,
    DarkTheme,
}

const COMMANDS: [(Command, &str, &str); 3] = [
    (Command::NewTab, "New tab", "Tabs"),
    (Command::LightTheme, "Switch to light theme", "Appearance"),
    (Command::DarkTheme, "Switch to dark theme", "Appearance"),
];

struct Gallery {
    tabs: Vec<Tab>,
    active: Option<u32>,
    next_tab: u32,
    palette: Option<CommandPaletteState>,
    page: Page,
    integrations: Integrations,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            tabs: vec![
                Tab {
                    id: 1,
                    title: "Notes".into(),
                    dirty: false,
                },
                Tab {
                    id: 2,
                    title: "Draft".into(),
                    dirty: true,
                },
            ],
            active: Some(1),
            next_tab: 3,
            palette: None,
            page: Page::default(),
            integrations: Integrations::default(),
        }
    }
}

impl Gallery {
    fn open_palette(&mut self) {
        if self.palette.is_none() {
            let mut state = CommandPaletteState::default();
            state.request_focus();
            self.palette = Some(state);
        }
    }

    fn add_tab(&mut self) {
        let id = self.next_tab;
        self.next_tab += 1;
        self.tabs.push(Tab {
            id,
            title: format!("Untitled {id}"),
            dirty: false,
        });
        self.active = Some(id);
    }

    fn show_tabs(&mut self, ui: &mut Ui) {
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .map(|tab| TabItem {
                id: tab.id,
                label: &tab.title,
                dirty: tab.dirty,
            })
            .collect();
        match TabBar::new(Id::unique("gallery.tabs")).show(ui, &tabs, self.active) {
            Some(TabBarEvent::Select(id)) => self.active = Some(id),
            Some(TabBarEvent::New) => self.add_tab(),
            Some(TabBarEvent::Close(id)) => {
                if let Some(index) = self.tabs.iter().position(|tab| tab.id == id) {
                    self.tabs.remove(index);
                    if self.active == Some(id) {
                        self.active = self
                            .tabs
                            .get(index)
                            .or_else(|| self.tabs.last())
                            .map(|tab| tab.id);
                    }
                }
            }
            Some(TabBarEvent::Detach(_)) | None => {}
        }
    }

    fn show_palette(&mut self, ctx: &egui::Context) {
        let Some(state) = self.palette.as_mut() else {
            return;
        };
        let event = CommandPalette::new(Id::unique("gallery.palette"))
            .show(ctx, state, |query| {
                let query = query.trim().to_ascii_lowercase();
                COMMANDS
                    .iter()
                    .filter(|(_, label, _)| label.to_ascii_lowercase().contains(&query))
                    .map(|&(id, label, detail)| PaletteItem { id, label, detail })
                    .collect()
            })
            .inner;
        if let Some(event) = event {
            self.palette = None;
            match event {
                CommandPaletteEvent::Submit(Some(Command::NewTab)) => self.add_tab(),
                CommandPaletteEvent::Submit(Some(Command::LightTheme)) => {
                    ctx.set_theme(Theme::Light);
                }
                CommandPaletteEvent::Submit(Some(Command::DarkTheme)) => {
                    ctx.set_theme(Theme::Dark);
                }
                CommandPaletteEvent::Submit(None) | CommandPaletteEvent::Dismiss => {}
            }
        }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ui.input_mut(|input| input.consume_shortcut(&OPEN_PALETTE)) {
            self.open_palette();
        }

        egui::Panel::bottom("gallery.bottom").show(ui, |ui| {
            let status = match self.page {
                Page::Workbench => format!("{} open tabs", self.tabs.len()),
                Page::Table => "egui_table".into(),
                Page::Plot => "egui_plot".into(),
                Page::Json => "egui_json_tree".into(),
                Page::Tree => "egui_ltreeview".into(),
                Page::Toast => "egui-toast".into(),
            };
            let shortcut = ui.ctx().format_shortcut(&OPEN_PALETTE);
            let palette_label = format!("Command Palette ({shortcut})");
            if StatusBar::new(Id::unique("gallery.status"))
                .show(
                    ui,
                    &[StatusItem::text(&status)],
                    &[StatusItem::button(&palette_label, ())],
                )
                .is_some()
            {
                self.open_palette();
            }
        });
        egui::Panel::left("gallery.navigation")
            .exact_size(150.0)
            .frame(
                egui::Frame::new()
                    .fill(ui.visuals().faint_bg_color)
                    .inner_margin(12.0),
            )
            .show(ui, |ui| {
                ui.heading("Components");
                ui.add_space(8.0);
                for (page, title) in [
                    (Page::Workbench, "Workbench"),
                    (Page::Table, "Data table"),
                    (Page::Plot, "Charts"),
                    (Page::Json, "JSON inspector"),
                    (Page::Tree, "File tree"),
                    (Page::Toast, "Notifications"),
                ] {
                    ui.selectable_value(&mut self.page, page, title);
                }
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(20.0))
            .show(ui, |ui| match self.page {
                Page::Workbench => {
                    self.show_tabs(ui);
                    ui.separator();
                    if let Some(tab) = self.tabs.iter().find(|tab| Some(tab.id) == self.active) {
                        ui.heading(&tab.title);
                        if tab.dirty {
                            ui.label("Unsaved changes");
                        }
                    } else {
                        ui.label("Open a tab with the + button or the command palette.");
                    }
                }
                Page::Table => self.integrations.show_table(ui),
                Page::Plot => self.integrations.show_plot(ui),
                Page::Json => self.integrations.show_json(ui),
                Page::Tree => self.integrations.show_tree(ui),
                Page::Toast => self.integrations.show_toast_demo(ui),
            });
        self.integrations.show_notifications(ui);
        self.show_palette(&ctx);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 570.0])
            .with_min_inner_size([430.0, 320.0]),
        ..Default::default()
    };
    eframe::run_native(
        "axeguiponent Gallery",
        options,
        Box::new(|cc| {
            integrations::configure_theme(&cc.egui_ctx);
            Ok(Box::new(Gallery::default()))
        }),
    )
}
