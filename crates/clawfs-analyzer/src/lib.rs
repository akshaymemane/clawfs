//! ClawFS Analyzer - File analysis engine
//!
//! This crate provides file analysis capabilities for ClawFS, including:
//! - File type detection
//! - Metadata extraction
//! - Content analysis
//! - Project detection
//! - AI-powered classification

pub mod analyzer;
pub mod classifier;
pub mod detector;
pub mod extractor;
pub mod metadata;
pub mod scanner;

// Re-exports for convenience
pub use analyzer::*;
pub use classifier::*;
pub use detector::*;
pub use extractor::*;
pub use metadata::*;
pub use scanner::*;

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::analyzer::FileAnalyzer;
    pub use crate::classifier::FileClassifier;
    pub use crate::detector::FileTypeDetector;
    pub use crate::extractor::ContentExtractor;
    pub use crate::metadata::FileMetadata;
    pub use crate::scanner::DirectoryScanner;
}