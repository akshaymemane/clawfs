//! CLI options and argument parsing

use clap::{Args, Subcommand};
use std::path::PathBuf;

/// Initialize ClawFS
#[derive(Args)]
pub struct InitOpts {
    /// Configuration file path
    #[arg(short, long)]
    pub config_path: Option<PathBuf>,
    
    /// Force overwrite of existing configuration
    #[arg(short, long)]
    pub force: bool,
}

/// Watch for file changes
#[derive(Args)]
pub struct WatchOpts {
    /// Configuration file path
    #[arg(short, long)]
    pub config: Option<PathBuf>,
    
    /// Daemon mode (run in background)
    #[arg(short, long)]
    pub daemon: bool,
    
    /// Log file path
    #[arg(short, long)]
    pub log_file: Option<PathBuf>,
    
    /// Watch specific directories (overrides config)
    #[arg(short, long)]
    pub watch: Vec<PathBuf>,
    
    /// Exclude specific directories (overrides config)
    #[arg(short, long)]
    pub exclude: Vec<PathBuf>,
}

/// Organize files once
#[derive(Args)]
pub struct OrganizeOpts {
    /// Configuration file path
    #[arg(short, long)]
    pub config: Option<PathBuf>,
    
    /// Dry run (show what would be done without actually doing it)
    #[arg(short, long)]
    pub dry_run: bool,
    
    /// Force organization without confirmation
    #[arg(short, long)]
    pub force: bool,
    
    /// Organize specific directories (overrides config)
    #[arg(short, long)]
    pub directories: Vec<PathBuf>,
    
    /// Maximum file size to process (in MB)
    #[arg(long)]
    pub max_size: Option<u64>,
    
    /// Skip backup creation
    #[arg(long)]
    pub no_backup: bool,
}

/// Show status
#[derive(Args)]
pub struct StatusOpts {
    /// Show detailed status
    #[arg(short, long)]
    pub detailed: bool,
    
    /// Show in JSON format
    #[arg(long)]
    pub json: bool,
}

/// Manage configuration
#[derive(Args)]
pub struct ConfigOpts {
    #[command(subcommand)]
    pub subcommand: ConfigSubcommand,
}

/// Configuration subcommands
#[derive(Subcommand)]
pub enum ConfigSubcommand {
    /// Show current configuration
    Show,
    
    /// Edit configuration in default editor
    Edit,
    
    /// Validate configuration
    Validate,
    
    /// Show configuration file path
    Path,
}

/// Analyze files
#[derive(Args)]
pub struct AnalyzeOpts {
    /// Configuration file path
    #[arg(short, long)]
    pub config: Option<PathBuf>,
    
    /// Show detailed analysis
    #[arg(short, long)]
    pub detailed: bool,
    
    /// Output in JSON format
    #[arg(long)]
    pub json: bool,
    
    /// Analyze specific files or directories
    pub paths: Vec<PathBuf>,
}

/// Manage organization rules
#[derive(Args)]
pub struct RulesOpts {
    #[command(subcommand)]
    pub subcommand: RulesSubcommand,
}

/// Rules subcommands
#[derive(Subcommand)]
pub enum RulesSubcommand {
    /// List all rules
    List,
    
    /// Create a new rule
    Create,
    
    /// Edit rules
    Edit,
    
    /// Import rules from file
    Import,
    
    /// Export rules to file
    Export,
}

/// Show statistics
#[derive(Args)]
pub struct StatsOpts {
    /// Show statistics for specific time period
    #[arg(short, long)]
    pub period: Option<String>,
    
    /// Output in JSON format
    #[arg(long)]
    pub json: bool,
    
    /// Reset statistics
    #[arg(long)]
    pub reset: bool,
}

/// Manage plugins
#[derive(Args)]
pub struct PluginsOpts {
    #[command(subcommand)]
    pub subcommand: PluginsSubcommand,
}

/// Plugins subcommands
#[derive(Subcommand)]
pub enum PluginsSubcommand {
    /// List all plugins
    List,
    
    /// Install a plugin
    Install,
    
    /// Uninstall a plugin
    Uninstall,
    
    /// Enable a plugin
    Enable,
    
    /// Disable a plugin
    Disable,
}

/// Generate shell completions
#[derive(Args)]
pub struct CompletionsOpts {
    /// Shell type
    #[arg(value_enum)]
    pub shell: clap_complete::Shell,
}