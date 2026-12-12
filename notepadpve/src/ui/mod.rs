//! UI layer: the virtualized text view and the application windows.
//! Only the visible lines are laid out, so a 100 MB file scrolls at constant cost.

pub mod zoom;
#[cfg(feature = "gui")]
pub mod app;
#[cfg(feature = "gui")]
pub mod editor_view;
#[cfg(feature = "gui")]
pub mod find_panel;
pub mod preview;
#[cfg(feature = "gui")]
pub mod viewer;
