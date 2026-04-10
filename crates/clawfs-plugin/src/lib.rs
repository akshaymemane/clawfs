//! ClawFS Plugin - Extensible plugin system
//!
//! This crate provides plugin functionality for ClawFS, including:
//! - Plugin loading and management
//! - Sandboxed execution
//! - Plugin API
//! - Hook system

pub mod api;
pub mod loader;
pub mod manager;
pub mod sandbox;
pub mod types;

// Re-exports for convenience
pub use api::*;
pub use loader::*;
pub use manager::*;
pub use sandbox::*;
pub use types::*;

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::api::PluginApi;
    pub use crate::loader::PluginLoader;
    pub use crate::manager::PluginManager;
    pub use crate::sandbox::PluginSandbox;
    pub use crate::types::*;
}