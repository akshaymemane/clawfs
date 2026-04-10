//! ClawFS Storage - Metadata storage and search
//!
//! This crate provides storage functionality for ClawFS, including:
//! - SQLite database for metadata
//! - Full-text search with Tantivy
//! - File indexing
//! - Query engine

pub mod database;
pub mod indexer;
pub mod query;
pub mod search;
pub mod storage;

// Re-exports for convenience
pub use database::*;
pub use indexer::*;
pub use query::*;
pub use search::*;
pub use storage::*;

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::database::Database;
    pub use crate::indexer::FileIndexer;
    pub use crate::query::QueryEngine;
    pub use crate::search::SearchEngine;
    pub use crate::storage::MetadataStorage;
}