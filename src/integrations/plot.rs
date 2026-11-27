//! Interactive plots with defaults for dashboard and inspector panels.

use egui::{Id, TextStyle, vec2};

pub use egui_plot as upstream;
use upstream::{Legend, Plot};

/// Build a plot with a crosshair, a compact legend, and padding around the data.
///
/// Use a distinct, stable `id` for each plot. The returned builder supports all
/// upstream items and options, including custom axes, zoom, and linked plots.
pub fn chart<'a>(id: Id) -> Plot<'a> {
    Plot::new("chart")
        .id(id)
        .height(260.0)
        .show_crosshair(true)
        .legend(Legend::default().text_style(TextStyle::Small))
        .set_margin_fraction(vec2(0.04, 0.08))
}
