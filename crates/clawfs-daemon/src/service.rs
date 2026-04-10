//! Background service for ClawFS

use crate::error::{Error, Result};
use clawfs_core::config::Config;
use clawfs_core::fs::{AsyncFileSystemWatcher, FileEvent, WatcherConfig};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex, RwLock};
use tracing::{debug, error, info, warn};

/// Background service for monitoring and organizing files
pub struct ClawfsDaemon {
    /// Service configuration
    config: Arc<RwLock<Config>>,
    
    /// File system watcher
    watcher: Option<AsyncFileSystemWatcher>,
    
    /// Event receiver for file system events
    event_receiver: Option<mpsc::UnboundedReceiver<Result<FileEvent>>>,
    
    /// Whether the service is running
    running: Arc<Mutex<bool>>,
    
    /// Service task handle
    service_task: Option<tokio::task::JoinHandle<()>>,
}

impl ClawfsDaemon {
    /// Create a new daemon instance
    pub fn new(config: Config) -> Self {
        Self {
            config: Arc::new(RwLock::new(config)),
            watcher: None,
            event_receiver: None,
            running: Arc::new(Mutex::new(false)),
            service_task: None,
        }
    }
    
    /// Start the daemon service
    pub async fn start(&mut self) -> Result<()> {
        let mut running = self.running.lock().await;
        if *running {
            return Err(Error::internal("Daemon is already running"));
        }
        
        info!("Starting ClawFS daemon...");
        
        // Load configuration
        let config = self.config.read().await;
        
        // Create watcher configuration from main config
        let watcher_config = WatcherConfig {
            watch_directories: config.monitoring.watch_directories.clone(),
            exclude_directories: config.monitoring.exclude_directories.clone(),
            exclude_patterns: config.monitoring.exclude_patterns.clone(),
            debounce_ms: config.monitoring.debounce_ms,
            follow_symlinks: config.monitoring.follow_symlinks,
            recursive: config.monitoring.recursive,
            max_file_size: config.monitoring.max_file_size,
        };
        
        // Create and start watcher
        let mut watcher = AsyncFileSystemWatcher::new(watcher_config)?;
        let event_sender = watcher.start().await?;
        
        // Create channel for service events
        let (service_sender, service_receiver) = mpsc::unbounded_channel();
        
        // Clone shared state for the task
        let config = self.config.clone();
        let running = self.running.clone();
        
        // Spawn service task
        let task = tokio::spawn(async move {
            info!("ClawFS daemon service task started");
            
            // Set running state
            *running.lock().await = true;
            
            // Process events
            while *running.lock().await {
                tokio::select! {
                    // Handle file system events
                    Some(event_result) = event_sender.recv() => {
                        match event_result {
                            Ok(event) => {
                                if let Err(e) = Self::handle_file_event(&config, event).await {
                                    error!("Failed to handle file event: {}", e);
                                }
                            }
                            Err(e) => {
                                error!("File system event error: {}", e);
                            }
                        }
                    }
                    
                    // Handle service commands
                    Some(cmd) = service_receiver.recv() => {
                        if let Err(e) = Self::handle_service_command(&config, cmd).await {
                            error!("Failed to handle service command: {}", e);
                        }
                    }
                    
                    // Check for shutdown
                    _ = tokio::time::sleep(tokio::time::Duration::from_millis(100)) => {
                        // Continue polling
                    }
                }
            }
            
            info!("ClawFS daemon service task stopped");
        });
        
        // Update instance state
        self.watcher = Some(watcher);
        self.event_receiver = Some(service_receiver);
        self.service_task = Some(task);
        *running = true;
        
        info!("ClawFS daemon started successfully");
        Ok(())
    }
    
    /// Stop the daemon service
    pub async fn stop(&mut self) -> Result<()> {
        let mut running = self.running.lock().await;
        if !*running {
            return Err(Error::internal("Daemon is not running"));
        }
        
        info!("Stopping ClawFS daemon...");
        
        // Stop the watcher
        if let Some(mut watcher) = self.watcher.take() {
            if let Err(e) = watcher.stop().await {
                error!("Failed to stop file system watcher: {}", e);
            }
        }
        
        // Stop the service task
        if let Some(task) = self.service_task.take() {
            *running = false;
            
            // Wait for task to complete
            if let Err(e) = task.await {
                error!("Failed to stop service task: {}", e);
            }
        }
        
        self.event_receiver = None;
        
        info!("ClawFS daemon stopped");
        Ok(())
    }
    
    /// Check if the daemon is running
    pub async fn is_running(&self) -> bool {
        *self.running.lock().await
    }
    
    /// Update the daemon configuration
    pub async fn update_config(&mut self, new_config: Config) -> Result<()> {
        let mut config = self.config.write().await;
        *config = new_config;
        
        // If the daemon is running, restart it with new configuration
        if self.is_running().await {
            self.stop().await?;
            self.start().await?;
        }
        
        Ok(())
    }
    
    /// Get the current configuration
    pub async fn get_config(&self) -> Config {
        self.config.read().await.clone()
    }
    
    /// Handle a file system event
    async fn handle_file_event(config: &Arc<RwLock<Config>>, event: FileEvent) -> Result<()> {
        let config = config.read().await;
        
        debug!("Handling file event: {:?}", event);
        
        match event {
            FileEvent::Created(path) => {
                info!("File created: {}", path.display());
                // TODO: Analyze and organize new file
            }
            FileEvent::Modified(path) => {
                info!("File modified: {}", path.display());
                // TODO: Re-analyze modified file
            }
            FileEvent::Deleted(path) => {
                info!("File deleted: {}", path.display());
                // TODO: Update index for deleted file
            }
            FileEvent::Renamed(old_path, new_path) => {
                info!("File renamed: {} -> {}", old_path.display(), new_path.display());
                // TODO: Update index for renamed file
            }
            FileEvent::DirCreated(path) => {
                info!("Directory created: {}", path.display());
                // TODO: Watch new directory if recursive mode is enabled
            }
            FileEvent::DirDeleted(path) => {
                info!("Directory deleted: {}", path.display());
                // TODO: Stop watching deleted directory
            }
        }
        
        Ok(())
    }
    
    /// Handle a service command
    async fn handle_service_command(config: &Arc<RwLock<Config>>, cmd: ServiceCommand) -> Result<()> {
        match cmd {
            ServiceCommand::OrganizePath(path) => {
                info!("Organizing path: {}", path.display());
                // TODO: Organize specific path
            }
            ServiceCommand::AnalyzePath(path) => {
                info!("Analyzing path: {}", path.display());
                // TODO: Analyze specific path
            }
            ServiceCommand::GetStatus => {
                info!("Getting service status");
                // TODO: Return service status
            }
            ServiceCommand::ReloadConfig => {
                info!("Reloading configuration");
                // TODO: Reload configuration from file
            }
        }
        
        Ok(())
    }
    
    /// Send a command to the running service
    pub async fn send_command(&self, cmd: ServiceCommand) -> Result<()> {
        if let Some(sender) = &self.event_receiver {
            sender.send(cmd)
                .map_err(|e| Error::internal(format!("Failed to send command: {}", e)))?;
            Ok(())
        } else {
            Err(Error::internal("Service is not running"))
        }
    }
}

/// Service commands that can be sent to the daemon
#[derive(Debug)]
pub enum ServiceCommand {
    /// Organize a specific path
    OrganizePath(PathBuf),
    
    /// Analyze a specific path
    AnalyzePath(PathBuf),
    
    /// Get service status
    GetStatus,
    
    /// Reload configuration
    ReloadConfig,
}

/// IPC (Inter-Process Communication) for the daemon
pub mod ipc {
    use super::*;
    use serde::{Deserialize, Serialize};
    use std::io;
    use tokio::net::{UnixListener, UnixStream};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    
    /// IPC server for daemon communication
    pub struct IpcServer {
        listener: UnixListener,
        socket_path: PathBuf,
    }
    
    impl IpcServer {
        /// Create a new IPC server
        pub async fn new(socket_path: PathBuf) -> Result<Self> {
            // Remove existing socket file
            if socket_path.exists() {
                std::fs::remove_file(&socket_path)?;
            }
            
            // Create parent directory if it doesn't exist
            if let Some(parent) = socket_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            
            // Bind to Unix socket
            let listener = UnixListener::bind(&socket_path)?;
            
            Ok(Self {
                listener,
                socket_path,
            })
        }
        
        /// Start the IPC server
        pub async fn start(&self, daemon: Arc<Mutex<ClawfsDaemon>>) -> Result<()> {
            info!("Starting IPC server on {}", self.socket_path.display());
            
            loop {
                match self.listener.accept().await {
                    Ok((stream, _)) => {
                        let daemon = daemon.clone();
                        tokio::spawn(async move {
                            if let Err(e) = Self::handle_connection(stream, daemon).await {
                                error!("Failed to handle IPC connection: {}", e);
                            }
                        });
                    }
                    Err(e) => {
                        error!("Failed to accept IPC connection: {}", e);
                    }
                }
            }
        }
        
        /// Handle a single IPC connection
        async fn handle_connection(
            mut stream: UnixStream,
            daemon: Arc<Mutex<ClawfsDaemon>>,
        ) -> Result<()> {
            // Read request
            let mut buf = Vec::new();
            stream.read_to_end(&mut buf).await?;
            
            // Parse request
            let request: IpcRequest = serde_json::from_slice(&buf)?;
            
            // Handle request
            let response = Self::handle_request(request, daemon).await?;
            
            // Send response
            let response_json = serde_json::to_vec(&response)?;
            stream.write_all(&response_json).await?;
            
            Ok(())
        }
        
        /// Handle an IPC request
        async fn handle_request(
            request: IpcRequest,
            daemon: Arc<Mutex<ClawfsDaemon>>,
        ) -> Result<IpcResponse> {
            let daemon = daemon.lock().await;
            
            match request {
                IpcRequest::Start => {
                    // Note: Starting is handled by the main process, not via IPC
                    Ok(IpcResponse::Error("Use the CLI to start the daemon".to_string()))
                }
                IpcRequest::Stop => {
                    // Note: Stopping is handled by the main process, not via IPC
                    Ok(IpcResponse::Error("Use the CLI to stop the daemon".to_string()))
                }
                IpcRequest::Status => {
                    let is_running = daemon.is_running().await;
                    Ok(IpcResponse::Status {
                        running: is_running,
                        watch_directories: if is_running {
                            // Get watch directories from watcher
                            // This is a simplified implementation
                            vec![]
                        } else {
                            vec![]
                        },
                    })
                }
                IpcRequest::OrganizePath(path) => {
                    if daemon.is_running().await {
                        daemon.send_command(ServiceCommand::OrganizePath(path)).await?;
                        Ok(IpcResponse::Success)
                    } else {
                        Ok(IpcResponse::Error("Daemon is not running".to_string()))
                    }
                }
                IpcRequest::AnalyzePath(path) => {
                    if daemon.is_running().await {
                        daemon.send_command(ServiceCommand::AnalyzePath(path)).await?;
                        Ok(IpcResponse::Success)
                    } else {
                        Ok(IpcResponse::Error("Daemon is not running".to_string()))
                    }
                }
                IpcRequest::ReloadConfig => {
                    if daemon.is_running().await {
                        daemon.send_command(ServiceCommand::ReloadConfig).await?;
                        Ok(IpcResponse::Success)
                    } else {
                        Ok(IpcResponse::Error("Daemon is not running".to_string()))
                    }
                }
            }
        }
        
        /// Clean up the socket file
        pub fn cleanup(&self) -> Result<()> {
            if self.socket_path.exists() {
                std::fs::remove_file(&self.socket_path)?;
            }
            Ok(())
        }
    }
    
    /// IPC requests that can be sent to the daemon
    #[derive(Debug, Serialize, Deserialize)]
    pub enum IpcRequest {
        /// Start the daemon
        Start,
        
        /// Stop the daemon
        Stop,
        
        /// Get daemon status
        Status,
        
        /// Organize a specific path
        OrganizePath(PathBuf),
        
        /// Analyze a specific path
        AnalyzePath(PathBuf),
        
        /// Reload configuration
        ReloadConfig,
    }
    
    /// IPC responses from the daemon
    #[derive(Debug, Serialize, Deserialize)]
    pub enum IpcResponse {
        /// Success response
        Success,
        
        /// Error response
        Error(String),
        
        /// Status response
        Status {
            running: bool,
            watch_directories: Vec<PathBuf>,
        },
        
        /// Data response
        Data(serde_json::Value),
    }
}