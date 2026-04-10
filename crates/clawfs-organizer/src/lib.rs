//! ClawFS Organizer - File organization engine
//!
//! This crate provides file organization capabilities for ClawFS, including:
//! - Rule-based organization
//! - Safe file operations
//! - Conflict resolution
//! - Backup management
//! - Undo functionality

pub mod engine;
pub mod operations;
pub mod rules;
pub mod scheduler;
pub mod validator;

// Re-exports for convenience
pub use engine::*;
pub use operations::*;
pub use rules::*;
pub use scheduler::*;
pub use validator::*;

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::engine::OrganizationEngine;
    pub use crate::operations::{FileOperation, OperationResult};
    pub use crate::rules::{OrganizationRule, RuleMatcher};
    pub use crate::scheduler::OrganizationScheduler;
    pub use crate::validator::OrganizationValidator;
}