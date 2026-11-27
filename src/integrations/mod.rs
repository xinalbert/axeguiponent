//! Optional components built on third-party crates compatible with egui 0.37.
//!
//! Each module also exposes its upstream crate for advanced use.

#[cfg(feature = "json")]
pub mod json;
#[cfg(feature = "plot")]
pub mod plot;
#[cfg(feature = "table")]
pub mod table;
#[cfg(feature = "toast")]
pub mod toast;
#[cfg(feature = "tree")]
pub mod tree;
