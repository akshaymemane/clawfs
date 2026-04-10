//! Error types for ClawFS Daemon

use thiserror::Error;

/// Main error type for ClawFS Daemon
#[derive(Error, Debug)]
pub enum Error {
    /// Service errors
    #[error("Service error: {0}")]
    Service(String),
    
    /// IPC errors
    #[error("IPC error: {0}")]
    Ipc(String),
    
    /// Configuration errors
    #[error("Configuration error: {0}")]
    Config(String),
    
    /// File system errors
    #[error("File system error: {0}")]
    FileSystem(String),
    
    /// I/O errors
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    
    /// JSON serialization/deserialization errors
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    /// Internal errors
    #[error("Internal error: {0}")]
    Internal(String),
    
    /// Custom error with context
    #[error("{0}")]
    Custom(String),
}

/// Result type alias for ClawFS Daemon
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// Create a service error
    pub fn service(msg: impl Into<String>) -> Self {
        Self::Service(msg.into())
    }
    
    /// Create an IPC error
    pub fn ipc(msg: impl Into<String>) -> Self {
        Self::Ipc(msg.into())
    }
    
    /// Create a configuration error
    pub fn config(msg: impl Into<String>) -> Self {
        Self::Config(msg.into())
    }
    
    /// Create a file system error
    pub fn filesystem(msg: impl Into<String>) -> Self {
        Self::FileSystem(msg.into())
    }
    
    /// Create an internal error
    pub fn internal(msg: impl Into<String>) -> Self {
        Self::Internal(msg.into())
    }
    
    /// Create a custom error
    pub fn custom(msg: impl Into<String>) -> Self {
        Self::Custom(msg.into())
    }
}