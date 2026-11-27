//! Composable controls for egui desktop applications.
//!
//! Each control accepts display data from the caller and returns user actions.

mod command_palette;
mod status_bar;
mod tab_bar;

pub use command_palette::{
    CommandPalette, CommandPaletteEvent, CommandPaletteState, CommandPaletteStyle, PaletteItem,
};
pub use status_bar::{StatusBar, StatusBarStyle, StatusItem};
pub use tab_bar::{TabBar, TabBarEvent, TabBarStyle, TabItem};
