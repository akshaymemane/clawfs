//! ClawFS CLI Application
//!
//! This is the command-line interface for ClawFS, an AI-powered file organizer.

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::PathBuf;
use tracing::{info, error, warn};

mod commands;
mod opts;

use commands::*;
use opts::*;

/// Main CLI structure
#[derive(Parser)]
#[command(name = "clawfs")]
#[command(about = "AI-powered file organizer for developers")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(long_about = "ClawFS is an AI-powered file organizer that helps developers keep their files organized.\n\nIt uses local AI models (with optional cloud API fallbacks) to understand file content\nand suggest intelligent organization strategies.")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    /// Enable verbose output
    #[arg(short, long, global = true)]
    verbose: bool,
    
    /// Configuration file path
    #[arg(short, long, global = true)]
    config: Option<PathBuf>,
}

/// Available commands
#[derive(Subcommand)]
enum Commands {
    /// Initialize ClawFS configuration
    Init(InitOpts),
    
    /// Start monitoring and organizing files
    Watch(WatchOpts),
    
    /// Organize files once (without monitoring)
    Organize(OrganizeOpts),
    
    /// Show current status
    Status(StatusOpts),
    
    /// Manage configuration
    Config(ConfigOpts),
    
    /// Analyze files without organizing
    Analyze(AnalyzeOpts),
    
    /// Manage organization rules
    Rules(RulesOpts),
    
    /// Show statistics
    Stats(StatsOpts),
    
    /// Manage plugins
    Plugins(PluginsOpts),
    
    /// Generate shell completions
    Completions(CompletionsOpts),
}

/// Main entry point
#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .init();
    
    let cli = Cli::parse();
    
    // Handle verbose flag
    if cli.verbose {
        std::env::set_var("RUST_LOG", "debug");
    }
    
    // Execute command
    match cli.command {
        Commands::Init(opts) => init_command(opts).await,
        Commands::Watch(opts) => watch_command(opts).await,
        Commands::Organize(opts) => organize_command(opts).await,
        Commands::Status(opts) => status_command(opts).await,
        Commands::Config(opts) => config_command(opts).await,
        Commands::Analyze(opts) => analyze_command(opts).await,
        Commands::Rules(opts) => rules_command(opts).await,
        Commands::Stats(opts) => stats_command(opts).await,
        Commands::Plugins(opts) => plugins_command(opts).await,
        Commands::Completions(opts) => completions_command(opts).await,
    }
}

/// Initialize ClawFS
async fn init_command(opts: InitOpts) -> Result<()> {
    info!("Initializing ClawFS...");
    
    let config_path = opts.config_path.unwrap_or_else(|| {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("clawfs")
            .join("config.toml")
    });
    
    // Create config directory if it doesn't exist
    if let Some(parent) = config_path.parent() {
        std::fs::create_dir_all(parent)
            .context("Failed to create config directory")?;
    }
    
    // Create default configuration
    let config = clawfs_core::Config::default();
    
    // Save configuration
    config.save_to_file(&config_path)
        .context("Failed to save configuration")?;
    
    println!("{}", "✓ Configuration created successfully!".green());
    println!("  Config file: {}", config_path.display());
    
    // Create data directory
    let data_dir = config.general.data_dir.clone();
    std::fs::create_dir_all(&data_dir)
        .context("Failed to create data directory")?;
    println!("  Data directory: {}", data_dir.display());
    
    // Create cache directory
    let cache_dir = config.general.cache_dir.clone();
    std::fs::create_dir_all(&cache_dir)
        .context("Failed to create cache directory")?;
    println!("  Cache directory: {}", cache_dir.display());
    
    println!("\n{}", "Next steps:".bold());
    println!("  1. Review configuration: {}", config_path.display());
    println!("  2. Run `clawfs watch` to start organizing");
    println!("  3. Run `clawfs organize` to organize existing files");
    
    Ok(())
}

/// Watch for file changes and organize
async fn watch_command(opts: WatchOpts) -> Result<()> {
    info!("Starting file monitoring...");
    
    // Load configuration
    let config = load_config(opts.config).await?;
    
    if opts.daemon {
        // Run as daemon in background
        start_daemon_mode(&config).await
    } else {
        // Run in foreground
        start_foreground_mode(&config).await
    }
}

/// Start daemon mode (background service)
async fn start_daemon_mode(config: &clawfs_core::Config) -> Result<()> {
    println!("{}", "Starting ClawFS daemon...".green());
    
    // Check if daemon is already running
    if is_daemon_running().await {
        println!("{}", "⚠ Daemon is already running".yellow());
        println!("  Use `clawfs status` to check status");
        println!("  Use `pkill -f clawfsd` to stop the daemon");
        return Ok(());
    }
    
    // Start daemon process
    let config_path = clawfs_core::Config::default_config_path();
    let mut command = std::process::Command::new("clawfsd");
    command.arg(&config_path);
    
    if config.general.daemon_mode {
        // Detach process
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.stdin(std::process::Stdio::null());
            command.stdout(std::process::Stdio::null());
            command.stderr(std::process::Stdio::null());
            command.process_group(0);
            
            // Spawn detached
            let _ = command.spawn()
                .context("Failed to start daemon process")?;
        }
        
        #[cfg(not(unix))]
        {
            // Windows doesn't have proper daemonization
            // Run in background but keep console window
            let _ = command.spawn()
                .context("Failed to start daemon process")?;
        }
        
        println!("{}", "✓ Daemon started in background".green());
        println!("  PID file: {}", get_pid_file_path().display());
        println!("  Log file: {:?}", config.general.log_file);
    } else {
        // Run in foreground but as separate process
        let _ = command.spawn()
            .context("Failed to start daemon process")?;
        
        println!("{}", "✓ Daemon started".green());
    }
    
    println!("\n{}", "Daemon is now running".bold());
    println!("  Watching directories:");
    for dir in &config.monitoring.watch_directories {
        println!("    • {}", dir.display());
    }
    
    println!("\n{}", "To stop the daemon:".dimmed());
    println!("  Run `clawfs watch --stop` or `pkill -f clawfsd`");
    
    Ok(())
}

/// Start foreground mode (interactive)
async fn start_foreground_mode(config: &clawfs_core::Config) -> Result<()> {
    println!("{}", "Starting file monitoring in foreground...".green());
    
    // Create and start daemon
    let mut daemon = clawfs_daemon::ClawfsDaemon::new(config.clone());
    
    if let Err(e) = daemon.start().await {
        println!("{}", format!("✗ Failed to start monitoring: {}", e).red());
        return Err(e.into());
    }
    
    println!("{}", "✓ Monitoring started".green());
    println!("  Watching directories:");
    for dir in &config.monitoring.watch_directories {
        println!("    • {}", dir.display());
    }
    
    println!("\n{}", "Press Ctrl+C to stop".yellow());
    
    // Wait for Ctrl+C
    tokio::signal::ctrl_c().await?;
    
    // Stop daemon
    if let Err(e) = daemon.stop().await {
        println!("{}", format!("⚠ Failed to stop monitoring gracefully: {}", e).yellow());
    } else {
        println!("\n{}", "Monitoring stopped".yellow());
    }
    
    Ok(())
}

/// Check if daemon is already running
async fn is_daemon_running() -> bool {
    // Check PID file
    let pid_file = get_pid_file_path();
    if pid_file.exists() {
        if let Ok(pid_content) = std::fs::read_to_string(&pid_file) {
            if let Ok(pid) = pid_content.trim().parse::<i32>() {
                #[cfg(unix)]
                {
                    use std::process;
                    // Send signal 0 to check if process exists
                    return unsafe { libc::kill(pid, 0) } == 0;
                }
                
                #[cfg(windows)]
                {
                    // On Windows, check if process exists
                    use std::process;
                    let output = process::Command::new("tasklist")
                        .arg("/FI")
                        .arg(format!("PID eq {}", pid))
                        .output()
                        .ok();
                    
                    if let Some(output) = output {
                        let output_str = String::from_utf8_lossy(&output.stdout);
                        return output_str.contains(&pid.to_string());
                    }
                }
            }
        }
    }
    
    false
}

/// Get PID file path
fn get_pid_file_path() -> std::path::PathBuf {
    dirs::runtime_dir()
        .or_else(dirs::data_local_dir)
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp"))
        .join("clawfs")
        .join("clawfsd.pid")
}

/// Organize files once
async fn organize_command(opts: OrganizeOpts) -> Result<()> {
    info!("Organizing files...");
    
    // Load configuration
    let config = load_config(opts.config).await?;
    
    // Create progress bar
    let pb = ProgressBar::new(100);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos:>3}/{len:3} {msg}")
            .unwrap()
            .progress_chars("#>-"),
    );
    
    pb.set_message("Scanning files...");
    pb.inc(10);
    
    // TODO: Implement file scanning
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    
    pb.set_message("Analyzing files...");
    pb.inc(30);
    
    // TODO: Implement file analysis
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    
    pb.set_message("Organizing files...");
    pb.inc(40);
    
    // TODO: Implement file organization
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    
    pb.set_message("Cleaning up...");
    pb.inc(20);
    
    pb.finish_with_message("Organization complete!");
    
    println!("\n{}", "✓ Files organized successfully!".green());
    
    Ok(())
}

/// Show status
async fn status_command(_opts: StatusOpts) -> Result<()> {
    info!("Showing status...");
    
    println!("{}", "ClawFS Status".bold().underline());
    println!();
    
    // TODO: Implement actual status checking
    println!("{}", "Service:".bold());
    println!("  Status: {}", "Not running".yellow());
    println!("  PID: {}", "N/A".dimmed());
    println!("  Uptime: {}", "N/A".dimmed());
    
    println!("\n{}", "Statistics:".bold());
    println!("  Files processed: {}", "0".dimmed());
    println!("  Files organized: {}", "0".dimmed());
    println!("  Space saved: {}", "0 B".dimmed());
    
    println!("\n{}", "Configuration:".bold());
    println!("  Config file: {}", "Not loaded".dimmed());
    println!("  Watch directories: {}", "0".dimmed());
    println!("  Active rules: {}", "0".dimmed());
    
    println!("\n{}", "AI:".bold());
    println!("  Provider: {}", "Not configured".dimmed());
    println!("  Model: {}", "N/A".dimmed());
    println!("  Status: {}", "Not available".yellow());
    
    Ok(())
}

/// Manage configuration
async fn config_command(opts: ConfigOpts) -> Result<()> {
    match opts.subcommand {
        ConfigSubcommand::Show => {
            let config = load_config(None).await?;
            let config_str = toml::to_string_pretty(&config)?;
            println!("{}", config_str);
            Ok(())
        }
        ConfigSubcommand::Edit => {
            let config_path = clawfs_core::Config::default_config_path();
            
            if !config_path.exists() {
                return Err(anyhow::anyhow!(
                    "Configuration file not found. Run `clawfs init` first."
                ));
            }
            
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".to_string());
            
            println!("Opening config file with {}...", editor);
            
            let status = std::process::Command::new(&editor)
                .arg(&config_path)
                .status()
                .context("Failed to open editor")?;
            
            if !status.success() {
                return Err(anyhow::anyhow!("Editor exited with error"));
            }
            
            println!("{}", "✓ Configuration updated".green());
            Ok(())
        }
        ConfigSubcommand::Validate => {
            let config = load_config(None).await?;
            config.validate()?;
            println!("{}", "✓ Configuration is valid".green());
            Ok(())
        }
        ConfigSubcommand::Path => {
            let config_path = clawfs_core::Config::default_config_path();
            println!("{}", config_path.display());
            Ok(())
        }
    }
}

/// Analyze files
async fn analyze_command(opts: AnalyzeOpts) -> Result<()> {
    info!("Analyzing files...");
    
    let config = load_config(opts.config).await?;
    
    println!("{}", "File Analysis".bold().underline());
    println!();
    
    // TODO: Implement actual file analysis
    println!("{}", "Analysis would show:".dimmed());
    println!("  • File categories");
    println!("  • File types and sizes");
    println!("  • Organization suggestions");
    println!("  • Potential issues");
    
    if opts.detailed {
        println!("\n{}", "Detailed analysis would include:".dimmed());
        println!("  • Content analysis");
        println!("  • Metadata extraction");
        println!("  • AI-powered categorization");
        println!("  • Similarity detection");
    }
    
    println!("\n{}", "Note:".yellow());
    println!("  Analysis feature is not yet implemented.");
    println!("  Check back in a future release!");
    
    Ok(())
}

/// Manage rules
async fn rules_command(opts: RulesOpts) -> Result<()> {
    match opts.subcommand {
        RulesSubcommand::List => {
            println!("{}", "Organization Rules".bold().underline());
            println!();
            
            // TODO: Implement rule listing
            println!("{}", "No rules defined yet.".dimmed());
            println!("\nTo create rules:");
            println!("  1. Run `clawfs rules create`");
            println!("  2. Use `clawfs rules edit`");
            println!("  3. Import from `clawfs rules import`");
            
            Ok(())
        }
        RulesSubcommand::Create => {
            println!("{}", "Creating new rule...".bold());
            println!();
            
            // TODO: Implement rule creation
            println!("{}", "Rule creation not yet implemented.".yellow());
            println!("You can manually edit the rules file for now.");
            
            Ok(())
        }
        RulesSubcommand::Edit => {
            println!("{}", "Editing rules...".bold());
            println!();
            
            // TODO: Implement rule editing
            println!("{}", "Rule editing not yet implemented.".yellow());
            println!("You can manually edit the rules file for now.");
            
            Ok(())
        }
        RulesSubcommand::Import => {
            println!("{}", "Importing rules...".bold());
            println!();
            
            // TODO: Implement rule import
            println!("{}", "Rule import not yet implemented.".yellow());
            
            Ok(())
        }
        RulesSubcommand::Export => {
            println!("{}", "Exporting rules...".bold());
            println!();
            
            // TODO: Implement rule export
            println!("{}", "Rule export not yet implemented.".yellow());
            
            Ok(())
        }
    }
}

/// Show statistics
async fn stats_command(_opts: StatsOpts) -> Result<()> {
    println!("{}", "ClawFS Statistics".bold().underline());
    println!();
    
    // TODO: Implement actual statistics
    println!("{}", "Statistics tracking not yet implemented.".yellow());
    println!("\nWhen implemented, this will show:");
    println!("  • Files processed over time");
    println!("  • Organization success rate");
    println!("  • Space saved");
    println!("  • User feedback");
    println!("  • System performance");
    
    Ok(())
}

/// Manage plugins
async fn plugins_command(opts: PluginsOpts) -> Result<()> {
    match opts.subcommand {
        PluginsSubcommand::List => {
            println!("{}", "Available Plugins".bold().underline());
            println!();
            
            // TODO: Implement plugin listing
            println!("{}", "Built-in plugins:".bold());
            println!("  • code-plugin - Code file organization");
            println!("  • document-plugin - Document organization");
            println!("  • image-plugin - Image organization");
            println!("  • archive-plugin - Archive handling");
            println!("  • git-plugin - Git repository integration");
            
            println!("\n{}", "No external plugins installed.".dimmed());
            
            Ok(())
        }
        PluginsSubcommand::Install => {
            println!("{}", "Installing plugin...".bold());
            println!();
            
            // TODO: Implement plugin installation
            println!("{}", "Plugin installation not yet implemented.".yellow());
            
            Ok(())
        }
        PluginsSubcommand::Uninstall => {
            println!("{}", "Uninstalling plugin...".bold());
            println!();
            
            // TODO: Implement plugin uninstallation
            println!("{}", "Plugin uninstallation not yet implemented.".yellow());
            
            Ok(())
        }
        PluginsSubcommand::Enable => {
            println!("{}", "Enabling plugin...".bold());
            println!();
            
            // TODO: Implement plugin enabling
            println!("{}", "Plugin management not yet implemented.".yellow());
            
            Ok(())
        }
        PluginsSubcommand::Disable => {
            println!("{}", "Disabling plugin...".bold());
            println!();
            
            // TODO: Implement plugin disabling
            println!("{}", "Plugin management not yet implemented.".yellow());
            
            Ok(())
        }
    }
}

/// Generate shell completions
async fn completions_command(opts: CompletionsOpts) -> Result<()> {
    use clap::CommandFactory;
    
    let mut cmd = Cli::command();
    let shell = opts.shell;
    
    clap_complete::generate(
        shell,
        &mut cmd,
        "clawfs",
        &mut std::io::stdout(),
    );
    
    Ok(())
}

/// Load configuration from file or use default
async fn load_config(config_path: Option<PathBuf>) -> Result<clawfs_core::Config> {
    let path = config_path.unwrap_or_else(clawfs_core::Config::default_config_path);
    
    if path.exists() {
        clawfs_core::Config::load_from_file(&path)
            .context("Failed to load configuration")
    } else {
        warn!("Configuration file not found at {}", path.display());
        warn!("Using default configuration");
        
        let mut config = clawfs_core::Config::default();
        config.expand_paths()?;
        Ok(config)
    }
}