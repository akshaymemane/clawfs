//! Configuration management for ClawFS

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// General settings
    pub general: GeneralConfig,
    
    /// File system monitoring settings
    pub monitoring: MonitoringConfig,
    
    /// Organization rules
    pub organization: OrganizationConfig,
    
    /// AI/ML settings
    pub ai: AiConfig,
    
    /// Plugin settings
    pub plugins: PluginConfig,
}

/// General configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    /// Whether to run in daemon mode
    pub daemon_mode: bool,
    
    /// Log level (error, warn, info, debug, trace)
    pub log_level: String,
    
    /// Log file path (optional)
    pub log_file: Option<PathBuf>,
    
    /// Data directory for ClawFS
    pub data_dir: PathBuf,
    
    /// Cache directory
    pub cache_dir: PathBuf,
}

/// File system monitoring configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    /// Directories to watch
    pub watch_directories: Vec<PathBuf>,
    
    /// Directories to exclude
    pub exclude_directories: Vec<PathBuf>,
    
    /// File patterns to exclude (glob patterns)
    pub exclude_patterns: Vec<String>,
    
    /// Debounce interval in milliseconds
    pub debounce_ms: u64,
    
    /// Maximum file size to process (in bytes)
    pub max_file_size: u64,
    
    /// Whether to follow symbolic links
    pub follow_symlinks: bool,
    
    /// Whether to watch recursively
    pub recursive: bool,
}

/// Organization configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizationConfig {
    /// Default organization mode
    pub mode: OrganizationMode,
    
    /// Whether to ask for confirmation before organizing
    pub ask_for_confirmation: bool,
    
    /// Whether to create backups before organizing
    pub create_backups: bool,
    
    /// Backup directory
    pub backup_dir: Option<PathBuf>,
    
    /// Maximum backup age in days
    pub max_backup_age_days: u32,
    
    /// Whether to keep organized files in original location (as symlinks)
    pub keep_symlinks: bool,
    
    /// Conflict resolution strategy
    pub conflict_resolution: ConflictResolution,
}

/// Organization mode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrganizationMode {
    /// Move files to organized locations
    Move,
    
    /// Copy files to organized locations
    Copy,
    
    /// Create symbolic links to organized locations
    Symlink,
    
    /// Only suggest organization, don't perform it
    Suggest,
}

/// Conflict resolution strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictResolution {
    /// Skip conflicting files
    Skip,
    
    /// Overwrite existing files
    Overwrite,
    
    /// Rename with suffix (e.g., file (1).txt)
    Rename,
    
    /// Ask user for each conflict
    Ask,
}

/// AI configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    /// AI provider to use
    pub provider: AiProvider,
    
    /// API key for cloud providers (optional for local providers)
    pub api_key: Option<String>,
    
    /// Base URL for API (for self-hosted providers)
    pub base_url: Option<String>,
    
    /// Model to use
    pub model: String,
    
    /// Whether to use local models when available
    pub prefer_local: bool,
    
    /// Local model directory
    pub local_model_dir: Option<PathBuf>,
    
    /// Maximum tokens for AI responses
    pub max_tokens: u32,
    
    /// Temperature for AI responses (0.0 to 2.0)
    pub temperature: f32,
    
    /// Whether to cache AI responses
    pub cache_responses: bool,
    
    /// Cache TTL in seconds
    pub cache_ttl_seconds: u64,
}

/// AI provider
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AiProvider {
    /// Local ONNX models
    Local,
    
    /// OpenAI API
    OpenAI,
    
    /// Anthropic Claude API
    Anthropic,
    
    /// DeepSeek API
    DeepSeek,
    
    /// Ollama (local or remote)
    Ollama,
    
    /// Hugging Face Inference API
    HuggingFace,
    
    /// Custom provider
    Custom,
}

/// Plugin configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    /// Enabled plugins
    pub enabled: Vec<String>,
    
    /// Plugin directories to search
    pub directories: Vec<PathBuf>,
    
    /// Whether to load plugins automatically
    pub auto_load: bool,
    
    /// Plugin sandboxing mode
    pub sandbox_mode: SandboxMode,
}

/// Plugin sandboxing mode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SandboxMode {
    /// No sandboxing (plugins run with full permissions)
    None,
    
    /// Restricted sandbox (limited file system access)
    Restricted,
    
    /// Full sandbox (isolated environment)
    Full,
}

impl Config {
    /// Create a default configuration
    pub fn default() -> Self {
        let data_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("~/.local/share/clawfs"))
            .join("clawfs");
        
        let cache_dir = dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("~/.cache"))
            .join("clawfs");
        
        Self {
            general: GeneralConfig {
                daemon_mode: false,
                log_level: "info".to_string(),
                log_file: None,
                data_dir,
                cache_dir,
            },
            monitoring: MonitoringConfig {
                watch_directories: vec![
                    PathBuf::from(dirs::home_dir().unwrap_or_default()),
                ],
                exclude_directories: vec![
                    PathBuf::from("node_modules"),
                    PathBuf::from(".git"),
                    PathBuf::from("target"),
                    PathBuf::from("__pycache__"),
                ],
                exclude_patterns: vec![
                    "*.tmp".to_string(),
                    "*.temp".to_string(),
                    "*.swp".to_string(),
                    "*.bak".to_string(),
                    ".*".to_string(), // Hidden files
                ],
                debounce_ms: 1000,
                max_file_size: 10 * 1024 * 1024, // 10 MB
                follow_symlinks: false,
                recursive: true,
            },
            organization: OrganizationConfig {
                mode: OrganizationMode::Suggest,
                ask_for_confirmation: true,
                create_backups: true,
                backup_dir: None,
                max_backup_age_days: 30,
                keep_symlinks: false,
                conflict_resolution: ConflictResolution::Rename,
            },
            ai: AiConfig {
                provider: AiProvider::Local,
                api_key: None,
                base_url: None,
                model: "clawfs-default".to_string(),
                prefer_local: true,
                local_model_dir: None,
                max_tokens: 1000,
                temperature: 0.7,
                cache_responses: true,
                cache_ttl_seconds: 3600,
            },
            plugins: PluginConfig {
                enabled: vec![
                    "code".to_string(),
                    "document".to_string(),
                    "image".to_string(),
                ],
                directories: vec![
                    PathBuf::from("~/.config/clawfs/plugins"),
                    PathBuf::from("/usr/local/share/clawfs/plugins"),
                ],
                auto_load: true,
                sandbox_mode: SandboxMode::Restricted,
            },
        }
    }
    
    /// Load configuration from a file
    pub fn load_from_file(path: &Path) -> crate::error::Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| crate::error::Error::config(format!("Failed to read config file: {}", e)))?;
        
        let config: Self = toml::from_str(&content)
            .map_err(|e| crate::error::Error::config(format!("Failed to parse config file: {}", e)))?;
        
        Ok(config)
    }
    
    /// Save configuration to a file
    pub fn save_to_file(&self, path: &Path) -> crate::error::Result<()> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| crate::error::Error::config(format!("Failed to serialize config: {}", e)))?;
        
        std::fs::write(path, content)
            .map_err(|e| crate::error::Error::config(format!("Failed to write config file: {}", e)))?;
        
        Ok(())
    }
    
    /// Get the default config file path
    pub fn default_config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("clawfs")
            .join("config.toml")
    }
    
    /// Expand paths in the configuration (e.g., ~ to home directory)
    pub fn expand_paths(&mut self) -> crate::error::Result<()> {
        // Helper function to expand a path
        fn expand_path(path: &Path) -> PathBuf {
            if let Some(path_str) = path.to_str() {
                if path_str.starts_with('~') {
                    if let Some(home) = dirs::home_dir() {
                        let rest = &path_str[1..];
                        return home.join(if rest.starts_with('/') { &rest[1..] } else { rest });
                    }
                }
            }
            path.to_path_buf()
        }
        
        // Expand general paths
        self.general.data_dir = expand_path(&self.general.data_dir);
        self.general.cache_dir = expand_path(&self.general.cache_dir);
        if let Some(log_file) = &self.general.log_file {
            self.general.log_file = Some(expand_path(log_file));
        }
        
        // Expand monitoring paths
        self.monitoring.watch_directories = self.monitoring.watch_directories
            .iter()
            .map(expand_path)
            .collect();
        self.monitoring.exclude_directories = self.monitoring.exclude_directories
            .iter()
            .map(expand_path)
            .collect();
        
        // Expand organization paths
        if let Some(backup_dir) = &self.organization.backup_dir {
            self.organization.backup_dir = Some(expand_path(backup_dir));
        }
        
        // Expand AI paths
        if let Some(local_model_dir) = &self.ai.local_model_dir {
            self.ai.local_model_dir = Some(expand_path(local_model_dir));
        }
        
        // Expand plugin paths
        self.plugins.directories = self.plugins.directories
            .iter()
            .map(expand_path)
            .collect();
        
        Ok(())
    }
    
    /// Validate the configuration
    pub fn validate(&self) -> crate::error::Result<()> {
        // Validate general settings
        if !["error", "warn", "info", "debug", "trace"].contains(&self.general.log_level.as_str()) {
            return Err(crate::error::Error::validation(
                "log_level must be one of: error, warn, info, debug, trace"
            ));
        }
        
        // Validate monitoring settings
        if self.monitoring.debounce_ms == 0 {
            return Err(crate::error::Error::validation(
                "debounce_ms must be greater than 0"
            ));
        }
        
        // Validate AI settings
        if self.ai.temperature < 0.0 || self.ai.temperature > 2.0 {
            return Err(crate::error::Error::validation(
                "temperature must be between 0.0 and 2.0"
            ));
        }
        
        if self.ai.max_tokens == 0 {
            return Err(crate::error::Error::validation(
                "max_tokens must be greater than 0"
            ));
        }
        
        Ok(())
    }
}