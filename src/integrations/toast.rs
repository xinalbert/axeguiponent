//! Theme-aware notifications with severity and sensible lifetimes.

use std::time::Duration;

use egui::{
    Align, Align2, Direction, Frame, Id, Label, Layout, ProgressBar, Response, RichText, Stroke,
    Ui, WidgetText,
};

pub use egui_toast as upstream;
pub use upstream::{Toast, ToastKind, ToastOptions, Toasts};

/// Create an independent stack that anchors to the bottom-right of the viewport.
///
/// Keep the returned stack in application state and call `show(ui)` every frame.
/// Add notifications from application events. Pass a different ID for each stack.
pub fn notification_stack(id: Id) -> Toasts {
    let mut stack = Toasts::with_id(id)
        .anchor(Align2::RIGHT_BOTTOM, (-16.0, -36.0))
        .direction(Direction::BottomUp)
        .pause_all_on_hover(true);
    for kind in [
        ToastKind::Info,
        ToastKind::Success,
        ToastKind::Warning,
        ToastKind::Error,
    ] {
        stack = stack.custom_contents(kind, show_toast);
    }
    stack
}

/// Create a notification. Info and success expire after four seconds, warnings
/// after seven seconds, and errors remain visible until dismissed.
///
/// The returned toast supports upstream settings such as a different timeout.
pub fn notification(kind: ToastKind, text: impl Into<WidgetText>) -> Toast {
    let duration = match kind {
        ToastKind::Error => None,
        ToastKind::Warning => Some(Duration::from_secs(7)),
        _ => Some(Duration::from_secs(4)),
    };
    Toast::new().kind(kind).text(text).options(
        ToastOptions::default()
            .duration(duration)
            .show_progress(false),
    )
}

fn show_toast(ui: &mut Ui, toast: &mut Toast) -> Response {
    let visuals = ui.visuals();
    let (severity, accent) = match toast.kind {
        ToastKind::Success => ("Success", visuals.hyperlink_color),
        ToastKind::Warning => ("Warning", visuals.warn_fg_color),
        ToastKind::Error => ("Error", visuals.error_fg_color),
        _ => ("Information", visuals.hyperlink_color),
    };
    let width = (ui.ctx().content_rect().width() - 56.0).clamp(0.0, 320.0);
    Frame::window(ui.style())
        .inner_margin(10.0)
        .corner_radius(8)
        .stroke(Stroke::new(1.0, accent))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.label(RichText::new(severity).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("Dismiss").clicked() {
                        toast.close();
                    }
                });
            });
            ui.add(Label::new(toast.text.clone()).wrap());
            if toast.options.show_progress {
                ui.add(
                    ProgressBar::new(toast.options.progress() as f32)
                        .desired_height(3.0)
                        .fill(accent),
                );
            }
        })
        .response
}
