//! ClawFS Models - AI and ML integration
//!
//! This crate provides AI/ML functionality for ClawFS, including:
//! - Local inference with ONNX
//! - Cloud AI provider integration
//! - File classification models
//! - Semantic analysis

pub mod ai;
pub mod classifier;
pub mod embeddings;
pub mod inference;
pub mod providers;

// Re-exports for convenience
pub use ai::*;
pub use classifier::*;
pub use embeddings::*;
pub use inference::*;
pub use providers::*;

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::ai::AiEngine;
    pub use crate::classifier::FileClassifier;
    pub use crate::embeddings::TextEmbedder;
    pub use crate::inference::ModelInference;
    pub use crate::providers::*;
}