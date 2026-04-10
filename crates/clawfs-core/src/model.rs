//! Data models for ClawFS

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// File metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    /// File path
    pub path: PathBuf,
    
    /// File name
    pub name: String,
    
    /// File extension
    pub extension: Option<String>,
    
    /// File size in bytes
    pub size: u64,
    
    /// File type (MIME type)
    pub file_type: String,
    
    /// Modification time
    pub modified: chrono::DateTime<chrono::Utc>,
    
    /// Creation time (if available)
    pub created: Option<chrono::DateTime<chrono::Utc>>,
    
    /// File permissions
    pub permissions: String,
    
    /// Whether file is a directory
    pub is_dir: bool,
    
    /// Whether file is a symbolic link
    pub is_symlink: bool,
    
    /// File hash (SHA-256)
    pub hash: Option<String>,
    
    /// File category
    pub category: FileCategory,
    
    /// File tags
    pub tags: Vec<String>,
    
    /// Project information (if part of a project)
    pub project: Option<ProjectInfo>,
    
    /// AI-generated description
    pub description: Option<String>,
    
    /// Custom metadata
    pub custom: serde_json::Value,
}

/// File category
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum FileCategory {
    /// Source code files
    Code,
    
    /// Documentation files
    Document,
    
    /// Image files
    Image,
    
    /// Audio files
    Audio,
    
    /// Video files
    Video,
    
    /// Archive files
    Archive,
    
    /// Data files (CSV, JSON, etc.)
    Data,
    
    /// Configuration files
    Config,
    
    /// Build artifacts
    Build,
    
    /// Test files
    Test,
    
    /// Log files
    Log,
    
    /// Temporary files
    Temporary,
    
    /// Unknown file type
    Unknown,
    
    /// Custom category
    Custom(String),
}

/// Project information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    /// Project name
    pub name: String,
    
    /// Project type (language/framework)
    pub project_type: ProjectType,
    
    /// Project root directory
    pub root: PathBuf,
    
    /// Version control system (if any)
    pub vcs: Option<VersionControl>,
    
    /// Build system (if any)
    pub build_system: Option<BuildSystem>,
    
    /// Dependencies
    pub dependencies: Vec<Dependency>,
    
    /// Project metadata
    pub metadata: serde_json::Value,
}

/// Project type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProjectType {
    /// Rust project
    Rust,
    
    /// JavaScript/TypeScript project
    JavaScript,
    
    /// Python project
    Python,
    
    /// Go project
    Go,
    
    /// Java project
    Java,
    
    /// C/C++ project
    Cpp,
    
    /// Ruby project
    Ruby,
    
    /// PHP project
    Php,
    
    /// Swift project
    Swift,
    
    /// Kotlin project
    Kotlin,
    
    /// Dart/Flutter project
    Dart,
    
    /// Web project (HTML/CSS)
    Web,
    
    /// Docker project
    Docker,
    
    /// Kubernetes project
    Kubernetes,
    
    /// Terraform project
    Terraform,
    
    /// Ansible project
    Ansible,
    
    /// Generic project
    Generic,
    
    /// Custom project type
    Custom(String),
}

/// Version control system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VersionControl {
    /// Git
    Git,
    
    /// Mercurial
    Hg,
    
    /// Subversion
    Svn,
    
    /// Fossil
    Fossil,
    
    /// Custom VCS
    Custom(String),
}

/// Build system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BuildSystem {
    /// Cargo (Rust)
    Cargo,
    
    /// NPM/Yarn (JavaScript)
    Npm,
    
    /// Pip/Poetry (Python)
    Pip,
    
    /// Go modules
    GoModules,
    
    /// Maven/Gradle (Java)
    Maven,
    
    /// CMake/Make (C/C++)
    Cmake,
    
    /// Bundler (Ruby)
    Bundler,
    
    /// Composer (PHP)
    Composer,
    
    /// Xcode (Swift)
    Xcode,
    
    /// Gradle (Kotlin)
    Gradle,
    
    /// Flutter (Dart)
    Flutter,
    
    /// Webpack/Vite (Web)
    Webpack,
    
    /// Docker Compose
    DockerCompose,
    
    /// Helm (Kubernetes)
    Helm,
    
    /// Custom build system
    Custom(String),
}

/// Dependency information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dependency {
    /// Dependency name
    pub name: String,
    
    /// Dependency version
    pub version: Option<String>,
    
    /// Dependency type
    pub dep_type: DependencyType,
    
    /// Whether dependency is dev dependency
    pub dev: bool,
    
    /// Whether dependency is optional
    pub optional: bool,
}

/// Dependency type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DependencyType {
    /// Runtime dependency
    Runtime,
    
    /// Development dependency
    Development,
    
    /// Build dependency
    Build,
    
    /// Test dependency
    Test,
    
    /// Peer dependency
    Peer,
    
    /// Optional dependency
    Optional,
    
    /// Custom dependency type
    Custom(String),
}

/// File organization rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizationRule {
    /// Rule name
    pub name: String,
    
    /// Rule description
    pub description: Option<String>,
    
    /// Rule priority (higher = more important)
    pub priority: i32,
    
    /// Rule conditions
    pub conditions: RuleConditions,
    
    /// Rule actions
    pub actions: RuleActions,
    
    /// Whether rule is enabled
    pub enabled: bool,
    
    /// Rule tags
    pub tags: Vec<String>,
}

/// Rule conditions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleConditions {
    /// File patterns to match (glob)
    pub patterns: Vec<String>,
    
    /// File extensions to match
    pub extensions: Vec<String>,
    
    /// File categories to match
    pub categories: Vec<FileCategory>,
    
    /// Minimum file size (bytes)
    pub min_size: Option<u64>,
    
    /// Maximum file size (bytes)
    pub max_size: Option<u64>,
    
    /// File age (days)
    pub age_days: Option<u32>,
    
    /// Project types to match
    pub project_types: Vec<ProjectType>,
    
    /// Custom conditions (JSON logic)
    pub custom: Option<serde_json::Value>,
}

/// Rule actions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleActions {
    /// Target directory
    pub target_dir: PathBuf,
    
    /// File naming pattern
    pub naming_pattern: Option<String>,
    
    /// Whether to create subdirectories by date
    pub create_date_subdirs: bool,
    
    /// Date format for subdirectories
    pub date_format: Option<String>,
    
    /// Whether to compress files
    pub compress: bool,
    
    /// Compression format
    pub compression_format: Option<CompressionFormat>,
    
    /// Whether to delete source after organizing
    pub delete_source: bool,
    
    /// Whether to create symbolic link
    pub create_symlink: bool,
    
    /// Custom actions (JSON)
    pub custom: Option<serde_json::Value>,
}

/// Compression format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CompressionFormat {
    /// ZIP format
    Zip,
    
    /// GZIP format
    Gzip,
    
    /// BZIP2 format
    Bzip2,
    
    /// XZ format
    Xz,
    
    /// Custom compression format
    Custom(String),
}

/// File operation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileOperationResult {
    /// Operation type
    pub operation: FileOperation,
    
    /// Source path
    pub source: PathBuf,
    
    /// Destination path (if any)
    pub destination: Option<PathBuf>,
    
    /// Whether operation was successful
    pub success: bool,
    
    /// Error message (if any)
    pub error: Option<String>,
    
    /// Operation timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    
    /// Operation metadata
    pub metadata: serde_json::Value,
}

/// File operation type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FileOperation {
    /// File move
    Move,
    
    /// File copy
    Copy,
    
    /// File delete
    Delete,
    
    /// File rename
    Rename,
    
    /// Symbolic link creation
    Symlink,
    
    /// Directory creation
    CreateDir,
    
    /// Directory deletion
    DeleteDir,
    
    /// File compression
    Compress,
    
    /// File extraction
    Extract,
    
    /// Custom operation
    Custom(String),
}

/// AI analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiAnalysisResult {
    /// File path
    pub file_path: PathBuf,
    
    /// Analysis type
    pub analysis_type: AiAnalysisType,
    
    /// Analysis result
    pub result: serde_json::Value,
    
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
    
    /// Model used for analysis
    pub model: String,
    
    /// Analysis timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    
    /// Processing time in milliseconds
    pub processing_time_ms: u64,
}

/// AI analysis type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AiAnalysisType {
    /// File classification
    Classification,
    
    /// Content summarization
    Summarization,
    
    /// Code analysis
    CodeAnalysis,
    
    /// Document analysis
    DocumentAnalysis,
    
    /// Image analysis
    ImageAnalysis,
    
    /// Audio analysis
    AudioAnalysis,
    
    /// Video analysis
    VideoAnalysis,
    
    /// Custom analysis
    Custom(String),
}

/// Plugin information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    /// Plugin name
    pub name: String,
    
    /// Plugin version
    pub version: String,
    
    /// Plugin description
    pub description: Option<String>,
    
    /// Plugin author
    pub author: Option<String>,
    
    /// Plugin license
    pub license: Option<String>,
    
    /// Plugin dependencies
    pub dependencies: Vec<PluginDependency>,
    
    /// Plugin capabilities
    pub capabilities: Vec<PluginCapability>,
    
    /// Plugin configuration schema
    pub config_schema: Option<serde_json::Value>,
    
    /// Plugin path
    pub path: PathBuf,
    
    /// Whether plugin is enabled
    pub enabled: bool,
}

/// Plugin dependency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDependency {
    /// Dependency name
    pub name: String,
    
    /// Dependency version requirement
    pub version: String,
    
    /// Whether dependency is optional
    pub optional: bool,
}

/// Plugin capability
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PluginCapability {
    /// File analysis
    FileAnalysis,
    
    /// File organization
    FileOrganization,
    
    /// File conversion
    FileConversion,
    
    /// File validation
    FileValidation,
    
    /// File search
    FileSearch,
    
    /// File indexing
    FileIndexing,
    
    /// AI integration
    AiIntegration,
    
    /// Cloud integration
    CloudIntegration,
    
    /// Custom capability
    Custom(String),
}

/// System status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStatus {
    /// ClawFS version
    pub version: String,
    
    /// Uptime in seconds
    pub uptime_seconds: u64,
    
    /// Memory usage in bytes
    pub memory_usage_bytes: u64,
    
    /// CPU usage percentage
    pub cpu_usage_percent: f32,
    
    /// Disk usage in bytes
    pub disk_usage_bytes: u64,
    
    /// Number of monitored directories
    pub monitored_directories: usize,
    
    /// Number of indexed files
    pub indexed_files: usize,
    
    /// Number of organization rules
    pub organization_rules: usize,
    
    /// Number of active plugins
    pub active_plugins: usize,
    
    /// AI provider status
    pub ai_provider_status: AiProviderStatus,
    
    /// Last organization time
    pub last_organization_time: Option<chrono::DateTime<chrono::Utc>>,
    
    /// Last error (if any)
    pub last_error: Option<String>,
}

/// AI provider status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiProviderStatus {
    /// Provider name
    pub provider: String,
    
    /// Whether provider is available
    pub available: bool,
    
    /// Last successful request time
    pub last_success: Option<chrono::DateTime<chrono::Utc>>,
    
    /// Error rate (0.0 to 1.0)
    pub error_rate: f32,
    
    /// Average response time in milliseconds
    pub avg_response_time_ms: u64,
    
    /// Token usage
    pub token_usage: TokenUsage,
}

/// Token usage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    /// Total tokens used
    pub total_tokens: u64,
    
    /// Prompt tokens used
    pub prompt_tokens: u64,
    
    /// Completion tokens used
    pub completion_tokens: u64,
    
    /// Cost in USD
    pub cost_usd: f64,
}

impl FileMetadata {
    /// Create new file metadata
    pub fn new(path: PathBuf) -> Self {
        let name = path.file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_string())
            .unwrap_or_default();
        
        let extension = path.extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_lowercase());
        
        Self {
            path,
            name,
            extension,
            size: 0,
            file_type: String::new(),
            modified: chrono::Utc::now(),
            created: None,
            permissions: String::new(),
            is_dir: false,
            is_symlink: false,
            hash: None,
            category: FileCategory::Unknown,
            tags: Vec::new(),
            project: None,
            description: None,
            custom: serde_json::Value::Null,
        }
    }
}

impl Default for FileMetadata {
    fn default() -> Self {
        Self::new(PathBuf::new())
    }
}