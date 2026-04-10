//! File system watcher implementation for ClawFS

use crate::error::{Error, Result};
use crate::fs::FileEvent;
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::{sleep, timeout};
use tracing::{debug, error, info, warn};

/// File system watcher for monitoring directory changes
pub struct FileSystemWatcher {
    /// Underlying notify watcher
    watcher: RecommendedWatcher,
    
    /// Event receiver
    event_receiver: Receiver<notify::Result<Event>>,
    
    /// Configuration
    config: WatcherConfig,
    
    /// Whether the watcher is running
    running: bool,
}

/// Configuration for the file system watcher
#[derive(Debug, Clone)]
pub struct WatcherConfig {
    /// Directories to watch
    pub watch_directories: Vec<PathBuf>,
    
    /// Directories to exclude
    pub exclude_directories: Vec<PathBuf>,
    
    /// File patterns to exclude (glob patterns)
    pub exclude_patterns: Vec<String>,
    
    /// Debounce interval in milliseconds
    pub debounce_ms: u64,
    
    /// Whether to follow symbolic links
    pub follow_symlinks: bool,
    
    /// Whether to watch recursively
    pub recursive: bool,
    
    /// Maximum file size to process (in bytes)
    pub max_file_size: u64,
}

impl Default for WatcherConfig {
    fn default() -> Self {
        Self {
            watch_directories: vec![
                dirs::home_dir().unwrap_or_default(),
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
            follow_symlinks: false,
            recursive: true,
            max_file_size: 10 * 1024 * 1024, // 10 MB
        }
    }
}

impl FileSystemWatcher {
    /// Create a new file system watcher with the given configuration
    pub fn new(config: WatcherConfig) -> Result<Self> {
        // Create channel for events
        let (event_sender, event_receiver) = channel();
        
        // Create watcher configuration
        let mut watcher_config = Config::default();
        watcher_config
            .with_poll_interval(Duration::from_millis(config.debounce_ms))
            .with_compare_contents(true);
        
        // Create the watcher
        let watcher = RecommendedWatcher::new(
            move |res: notify::Result<Event>| {
                if let Err(e) = event_sender.send(res) {
                    error!("Failed to send file system event: {}", e);
                }
            },
            watcher_config,
        )
        .map_err(|e| Error::filesystem(format!("Failed to create file system watcher: {}", e)))?;
        
        Ok(Self {
            watcher,
            event_receiver,
            config,
            running: false,
        })
    }
    
    /// Start watching the configured directories
    pub fn start(&mut self) -> Result<()> {
        if self.running {
            return Err(Error::filesystem("Watcher is already running"));
        }
        
        info!("Starting file system watcher...");
        
        // Add watch directories
        for dir in &self.config.watch_directories {
            if dir.exists() && dir.is_dir() {
                let mode = if self.config.recursive {
                    RecursiveMode::Recursive
                } else {
                    RecursiveMode::NonRecursive
                };
                
                self.watcher
                    .watch(dir, mode)
                    .map_err(|e| {
                        Error::filesystem(format!("Failed to watch directory {}: {}", dir.display(), e))
                    })?;
                
                info!("Watching directory: {}", dir.display());
            } else {
                warn!("Directory does not exist or is not a directory: {}", dir.display());
            }
        }
        
        self.running = true;
        info!("File system watcher started");
        
        Ok(())
    }
    
    /// Stop watching directories
    pub fn stop(&mut self) -> Result<()> {
        if !self.running {
            return Err(Error::filesystem("Watcher is not running"));
        }
        
        info!("Stopping file system watcher...");
        
        // Stop watching all directories
        for dir in &self.config.watch_directories {
            if let Err(e) = self.watcher.unwatch(dir) {
                warn!("Failed to unwatch directory {}: {}", dir.display(), e);
            }
        }
        
        self.running = false;
        info!("File system watcher stopped");
        
        Ok(())
    }
    
    /// Check if the watcher is running
    pub fn is_running(&self) -> bool {
        self.running
    }
    
    /// Get the next file system event (blocking)
    pub fn next_event(&self) -> Option<Result<FileEvent>> {
        match self.event_receiver.recv() {
            Ok(Ok(event)) => Some(self.process_event(event)),
            Ok(Err(e)) => Some(Err(Error::filesystem(format!("File system event error: {}", e)))),
            Err(_) => None, // Channel closed
        }
    }
    
    /// Try to get the next file system event (non-blocking)
    pub fn try_next_event(&self) -> Option<Result<FileEvent>> {
        match self.event_receiver.try_recv() {
            Ok(Ok(event)) => Some(self.process_event(event)),
            Ok(Err(e)) => Some(Err(Error::filesystem(format!("File system event error: {}", e)))),
            Err(_) => None, // No events available or channel closed
        }
    }
    
    /// Process a raw notify event into a ClawFS FileEvent
    fn process_event(&self, event: Event) -> Result<FileEvent> {
        debug!("Raw file system event: {:?}", event);
        
        // Filter out events for excluded directories and patterns
        for path in &event.paths {
            if self.should_exclude_path(path) {
                debug!("Excluding event for path: {}", path.display());
                return Err(Error::filesystem("Event excluded by filter"));
            }
        }
        
        // Convert notify event to ClawFS event
        match event.kind {
            EventKind::Create(_) => {
                if event.paths.len() == 1 {
                    let path = event.paths[0].clone();
                    if path.is_dir() {
                        Ok(FileEvent::DirCreated(path))
                    } else {
                        Ok(FileEvent::Created(path))
                    }
                } else {
                    // Multiple files created - take the first one
                    let path = event.paths[0].clone();
                    Ok(FileEvent::Created(path))
                }
            }
            EventKind::Modify(_) => {
                if event.paths.len() == 1 {
                    Ok(FileEvent::Modified(event.paths[0].clone()))
                } else {
                    // Multiple files modified - take the first one
                    Ok(FileEvent::Modified(event.paths[0].clone()))
                }
            }
            EventKind::Remove(_) => {
                if event.paths.len() == 1 {
                    let path = event.paths[0].clone();
                    // We can't determine if it's a file or directory after removal
                    // Assume it's a file for now
                    Ok(FileEvent::Deleted(path))
                } else {
                    // Multiple files removed - take the first one
                    Ok(FileEvent::Deleted(event.paths[0].clone()))
                }
            }
            EventKind::Rename(_, _) => {
                if event.paths.len() >= 2 {
                    let old_path = event.paths[0].clone();
                    let new_path = event.paths[1].clone();
                    Ok(FileEvent::Renamed(old_path, new_path))
                } else {
                    Err(Error::filesystem("Rename event without enough paths"))
                }
            }
            EventKind::Any => {
                // Generic event - try to determine type from paths
                if event.paths.is_empty() {
                    Err(Error::filesystem("Event without paths"))
                } else {
                    // Default to modified event
                    Ok(FileEvent::Modified(event.paths[0].clone()))
                }
            }
            EventKind::Other => {
                debug!("Unknown file system event: {:?}", event);
                Err(Error::filesystem("Unknown event type"))
            }
            _ => {
                debug!("Unhandled file system event: {:?}", event);
                Err(Error::filesystem("Unhandled event type"))
            }
        }
    }
    
    /// Check if a path should be excluded from monitoring
    fn should_exclude_path(&self, path: &Path) -> bool {
        // Check if path is in excluded directories
        for exclude_dir in &self.config.exclude_directories {
            if path.starts_with(exclude_dir) {
                return true;
            }
        }
        
        // Check if path matches exclude patterns
        if let Some(path_str) = path.to_str() {
            for pattern in &self.config.exclude_patterns {
                if let Ok(matcher) = glob::Pattern::new(pattern) {
                    if matcher.matches(path_str) {
                        return true;
                    }
                }
            }
        }
        
        // Check file size if it's a file
        if path.is_file() {
            if let Ok(metadata) = std::fs::metadata(path) {
                if metadata.len() > self.config.max_file_size {
                    return true;
                }
            }
        }
        
        false
    }
    
    /// Add a directory to watch
    pub fn add_watch_directory(&mut self, dir: &Path) -> Result<()> {
        if !self.running {
            return Err(Error::filesystem("Watcher is not running"));
        }
        
        if dir.exists() && dir.is_dir() {
            let mode = if self.config.recursive {
                RecursiveMode::Recursive
            } else {
                RecursiveMode::NonRecursive
            };
            
            self.watcher
                .watch(dir, mode)
                .map_err(|e| {
                    Error::filesystem(format!("Failed to watch directory {}: {}", dir.display(), e))
                })?;
            
            info!("Added watch directory: {}", dir.display());
            self.config.watch_directories.push(dir.to_path_buf());
            
            Ok(())
        } else {
            Err(Error::filesystem(format!("Directory does not exist or is not a directory: {}", dir.display())))
        }
    }
    
    /// Remove a directory from watch list
    pub fn remove_watch_directory(&mut self, dir: &Path) -> Result<()> {
        if !self.running {
            return Err(Error::filesystem("Watcher is not running"));
        }
        
        self.watcher
            .unwatch(dir)
            .map_err(|e| {
                Error::filesystem(format!("Failed to unwatch directory {}: {}", dir.display(), e))
            })?;
        
        // Remove from configuration
        self.config.watch_directories.retain(|d| d != dir);
        
        info!("Removed watch directory: {}", dir.display());
        
        Ok(())
    }
    
    /// Get the current watch directories
    pub fn watch_directories(&self) -> &[PathBuf] {
        &self.config.watch_directories
    }
    
    /// Update the watcher configuration
    pub fn update_config(&mut self, config: WatcherConfig) -> Result<()> {
        if self.running {
            // Stop watching current directories
            for dir in &self.config.watch_directories {
                let _ = self.watcher.unwatch(dir);
            }
            
            // Update configuration
            self.config = config;
            
            // Start watching new directories
            for dir in &self.config.watch_directories {
                if dir.exists() && dir.is_dir() {
                    let mode = if self.config.recursive {
                        RecursiveMode::Recursive
                    } else {
                        RecursiveMode::NonRecursive
                    };
                    
                    self.watcher
                        .watch(dir, mode)
                        .map_err(|e| {
                            Error::filesystem(format!("Failed to watch directory {}: {}", dir.display(), e))
                        })?;
                }
            }
        } else {
            // Just update configuration
            self.config = config;
        }
        
        Ok(())
    }
}

/// Async file system watcher for use with Tokio
pub struct AsyncFileSystemWatcher {
    /// Underlying watcher
    watcher: FileSystemWatcher,
    
    /// Event sender for async consumers
    event_sender: Option<UnboundedSender<Result<FileEvent>>>,
    
    /// Handle to the watcher task
    watcher_task: Option<tokio::task::JoinHandle<()>>,
}

impl AsyncFileSystemWatcher {
    /// Create a new async file system watcher
    pub fn new(config: WatcherConfig) -> Result<Self> {
        let watcher = FileSystemWatcher::new(config)?;
        
        Ok(Self {
            watcher,
            event_sender: None,
            watcher_task: None,
        })
    }
    
    /// Start the async watcher
    pub async fn start(&mut self) -> Result<UnboundedSender<Result<FileEvent>>> {
        if self.watcher_task.is_some() {
            return Err(Error::filesystem("Async watcher is already running"));
        }
        
        // Start the underlying watcher
        self.watcher.start()?;
        
        // Create channel for async events
        let (event_sender, mut event_receiver) = tokio::sync::mpsc::unbounded_channel();
        
        // Clone watcher for the task
        let mut watcher = self.watcher.clone();
        
        // Spawn watcher task
        let task = tokio::spawn(async move {
            info!("Async file system watcher task started");
            
            while watcher.is_running() {
                // Get next event with timeout
                match timeout(Duration::from_millis(100), tokio::task::spawn_blocking({
                    let watcher = &watcher;
                    move || watcher.next_event()
                })).await {
                    Ok(Ok(Some(event))) => {
                        // Send event to channel
                        if let Err(e) = event_sender.send(event) {
                            error!("Failed to send async file event: {}", e);
                            break;
                        }
                    }
                    Ok(Ok(None)) => {
                        // No events, channel closed
                        break;
                    }
                    Ok(Err(e)) => {
                        error!("Error processing file event: {}", e);
                    }
                    Err(_) => {
                        // Timeout, continue polling
                        continue;
                    }
                }
            }
            
            info!("Async file system watcher task stopped");
        });
        
        self.event_sender = Some(event_sender.clone());
        self.watcher_task = Some(task);
        
        Ok(event_sender)
    }
    
    /// Stop the async watcher
    pub async fn stop(&mut self) -> Result<()> {
        if let Some(task) = self.watcher_task.take() {
            // Stop the underlying watcher
            self.watcher.stop()?;
            
            // Wait for task to complete
            task.await.map_err(|e| {
                Error::filesystem(format!("Failed to stop watcher task: {}", e))
            })?;
            
            self.event_sender = None;
        }
        
        Ok(())
    }
    
    /// Check if the async watcher is running
    pub fn is_running(&self) -> bool {
        self.watcher_task.is_some()
    }
}

impl Clone for FileSystemWatcher {
    fn clone(&self) -> Self {
        // Note: This creates a new watcher with the same configuration
        // but doesn't copy the running state or event receiver
        FileSystemWatcher::new(self.config.clone())
            .expect("Failed to clone file system watcher")
    }
}

impl Clone for WatcherConfig {
    fn clone(&self) -> Self {
        Self {
            watch_directories: self.watch_directories.clone(),
            exclude_directories: self.exclude_directories.clone(),
            exclude_patterns: self.exclude_patterns.clone(),
            debounce_ms: self.debounce_ms,
            follow_symlinks: self.follow_symlinks,
            recursive: self.recursive,
            max_file_size: self.max_file_size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::fs::{self, File};
    use std::io::Write;
    
    #[test]
    fn test_watcher_config_default() {
        let config = WatcherConfig::default();
        assert!(!config.watch_directories.is_empty());
        assert!(!config.exclude_directories.is_empty());
        assert!(!config.exclude_patterns.is_empty());
        assert!(config.debounce_ms > 0);
        assert!(config.max_file_size > 0);
    }
    
    #[test]
    fn test_should_exclude_path() {
        let config = WatcherConfig {
            exclude_directories: vec![
                PathBuf::from("/tmp/exclude"),
                PathBuf::from("node_modules"),
            ],
            exclude_patterns: vec![
                "*.tmp".to_string(),
                ".*".to_string(),
            ],
            max_file_size: 1024, // 1 KB
            ..Default::default()
        };
        
        let watcher = FileSystemWatcher::new(config).unwrap();
        
        // Test directory exclusion
        assert!(watcher.should_exclude_path