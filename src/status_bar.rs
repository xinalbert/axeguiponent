use egui::{Button, Color32, FontId, Id, Label, RichText, Sides, Stroke, TextStyle, Ui, Vec2};
use std::fmt::Debug;
use std::hash::Hash;

/// A text status or a button with a caller-owned action ID.
pub struct StatusItem<'a, T> {
    pub label: &'a str,
    pub action: Option<T>,
    pub color: Option<Color32>,
}

impl<'a, T> StatusItem<'a, T> {
    pub fn text(label: &'a str) -> Self {
        Self {
            label,
            action: None,
            color: None,
        }
    }

    pub fn button(label: &'a str, action: T) -> Self {
        Self {
            label,
            action: Some(action),
            color: None,
        }
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
}

/// Shared appearance for both sides of a status bar.
pub struct StatusBarStyle {
    pub font: FontId,
    pub text: Color32,
    pub button_fill: Color32,
    pub item_height: f32,
}

impl StatusBarStyle {
    /// Derive the style from the current egui theme.
    pub fn from_ui(ui: &Ui) -> Self {
        Self {
            font: TextStyle::Small.resolve(ui.style()),
            text: ui.visuals().text_color(),
            button_fill: ui.visuals().widgets.inactive.weak_bg_fill,
            item_height: ui.spacing().interact_size.y,
        }
    }

    fn show_item<T: Copy + Hash + Debug>(
        &self,
        ui: &mut Ui,
        item: &StatusItem<'_, T>,
    ) -> Option<T> {
        let text = RichText::new(item.label)
            .font(self.font.clone())
            .color(item.color.unwrap_or(self.text));
        if let Some(action) = item.action {
            ui.push_id(action, |ui| {
                ui.add(
                    Button::new(text)
                        .truncate()
                        .fill(self.button_fill)
                        .stroke(Stroke::NONE)
                        .min_size(Vec2::new(30.0, self.item_height)),
                )
            })
            .inner
            .clicked()
            .then_some(action)
        } else {
            ui.add(Label::new(text).truncate());
            None
        }
    }
}

/// An embedded status row with left- and right-aligned items.
pub struct StatusBar {
    id: Id,
    style: Option<StatusBarStyle>,
}

impl StatusBar {
    /// Give each status bar instance a distinct egui ID.
    pub fn new(id: Id) -> Self {
        Self { id, style: None }
    }

    pub fn style(mut self, style: StatusBarStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Items on each side are supplied in visual left-to-right order.
    /// Action IDs must be stable and unique within their side.
    pub fn show<T: Copy + Hash + Debug>(
        self,
        ui: &mut Ui,
        left: &[StatusItem<'_, T>],
        right: &[StatusItem<'_, T>],
    ) -> Option<T> {
        let style = self.style.unwrap_or_else(|| StatusBarStyle::from_ui(ui));
        let (left_action, right_action) = ui
            .push_id(self.id, |ui| {
                ui.spacing_mut().item_spacing.x = ui.spacing().item_spacing.x.max(8.0);
                Sides::new()
                    .height(style.item_height)
                    .shrink_left()
                    .truncate()
                    .show(
                        ui,
                        |ui| {
                            let mut action = None;
                            for item in left {
                                action = style.show_item(ui, item).or(action);
                            }
                            action
                        },
                        |ui| {
                            let mut action = None;
                            for item in right.iter().rev() {
                                action = style.show_item(ui, item).or(action);
                            }
                            action
                        },
                    )
            })
            .inner;
        left_action.or(right_action)
    }
}
