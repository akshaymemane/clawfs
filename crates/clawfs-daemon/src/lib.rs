//! Background service for ClawFS

pub mod error;
pub mod service;

// Re-exports
pub use error::{Error, Result};
pub use service::{ClawfsDaemon, ServiceCommand};

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::error::{Error, Result};
    pub use crate::service::{ClawfsDaemon, ServiceCommand};
}