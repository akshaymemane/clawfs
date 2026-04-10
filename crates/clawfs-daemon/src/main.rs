//! ClawFS Daemon - Background service for file organization

use anyhow::{Context, Result};
use clawfs_core::config::Config;
use clawfs_daemon::ClawfsDaemon;
use std::path::PathBuf;
use tokio::signal;
use tracing::{error, info, warn};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .init();
    
    info!("Starting ClawFS Daemon...");
    
    // Parse command line arguments
    let args: Vec<String> = std::env::args().collect();
    let config_path = if args.len() > 1 {
        PathBuf::from(&args[1])
    } else {
        Config::default_config_path()
    };
    
    // Load configuration
    let config = if config_path.exists() {
        Config::load_from_file(&config_path)
            .context("Failed to load configuration")?
    } else {
        warn!("Configuration file not found at {}", config_path.display());
        warn!("Using default configuration");
        
        let mut config = Config::default();
        config.expand_paths()?;
        config
    };
    
    // Create and start daemon
    let mut daemon = ClawfsDaemon::new(config);
    
    if let Err(e) = daemon.start().await {
        error!("Failed to start daemon: {}", e);
        return Err(e.into());
    }
    
    info!("ClawFS Daemon started successfully");
    
    // Wait for shutdown signal
    wait_for_shutdown().await;
    
    // Stop daemon
    info!("Shutting down ClawFS Daemon...");
    
    if let Err(e) = daemon.stop().await {
        error!("Failed to stop daemon: {}", e);
        return Err(e.into());
    }
    
    info!("ClawFS Daemon stopped");
    Ok(())
}

/// Wait for shutdown signal (Ctrl+C or SIGTERM)
async fn wait_for_shutdown() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };
    
    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };
    
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    
    tokio::select! {
        _ = ctrl_c => {
            info!("Received Ctrl+C, shutting down...");
        }
        _ = terminate => {
            info!("Received SIGTERM, shutting down...");
        }
    }
}