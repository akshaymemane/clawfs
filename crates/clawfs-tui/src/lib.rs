//! ClawFS TUI - Terminal user interface
//!
//! This crate provides terminal UI functionality for ClawFS, including:
//! - Interactive dashboard
//! - File browser
//! - Organization preview
//! - Configuration interface

pub mod app;
pub mod components;
pub mod dashboard;
pub mod events;
pub mod ui;

// Re-exports for convenience
pub use app::*;
pub use components::*;
pub use dashboard::*;
pub use events::*;
pub use ui::*;

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::app::TuiApp;
    pub use crate::components::*;
    pub use crate::dashboard::Dashboard;
    pub use crate::events::AppEvent;
    pub use crate::ui::TuiRenderer;
}