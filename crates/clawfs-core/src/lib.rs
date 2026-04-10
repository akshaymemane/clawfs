//! ClawFS Core Library
//!
//! This crate provides the core functionality for ClawFS, including:
//! - Configuration management
//! - Error types
//! - File system utilities
//! - Common data structures

pub mod config;
pub mod error;
pub mod fs;
pub mod model;
pub mod util;

// Re-exports for convenience
pub use config::*;
pub use error::*;
pub use fs::*;
pub use model::*;
pub use util::*;

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::error::{Error, Result};
    pub use crate::config::Config;
    pub use crate::model::*;
    pub use crate::fs::*;
}