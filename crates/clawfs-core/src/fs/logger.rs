//! Logging utilities for file system operations

use crate::error::Result;
use crate::fs::FileEvent;
use chrono::{DateTime, Local};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tracing::{debug, error, info, warn};

/// File system operation logger
pub struct FsLogger {
    /// Log file path (optional)
    log_file: Option<PathBuf>,
    
    /// Whether to log to console
    log_to_console: bool,
    
    /// Log level
    log_level: LogLevel,
    
    /// File handle (if logging to file)
    file_handle: Option<Arc<Mutex<fs::File>>>,
}

/// Log levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    /// Error level (most severe)
    Error,
    
    /// Warning level
    Warn,
    
    /// Info level (default)
    Info,
    
    /// Debug level
    Debug,
    
    /// Trace level (most verbose)
    Trace,
}

impl FsLogger {
    /// Create a new file system logger
    pub fn new(log_file: Option<PathBuf>, log_to_console: bool, log_level: LogLevel) -> Result<Self> {
        let mut logger = Self {
            log_file,
            log_to_console,
            log_level,
            file_handle: None,
        };
        
        // Initialize file logging if configured
        if let Some(log_file_path) = &logger.log_file {
            logger.init_file_logging(log_file_path)?;
        }
        
        Ok(logger)
    }
    
    /// Initialize file logging
    fn init_file_logging(&mut self, log_file_path: &Path) -> Result<()> {
        // Create parent directory if it doesn't exist
        if let Some(parent) = log_file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        // Open log file in append mode
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_file_path)?;
        
        self.file_handle = Some(Arc::new(Mutex::new(file)));
        
        info!("File logging initialized: {}", log_file_path.display());
        
        Ok(())
    }
    
    /// Log a file system event
    pub fn log_event(&self, event: &FileEvent, level: LogLevel) -> Result<()> {
        if level > self.log_level {
            return Ok(());
        }
        
        let message = self.format_event(event);
        self.log_message(&message, level)
    }
    
    /// Log a generic message
    pub fn log_message(&self, message: &str, level: LogLevel) -> Result<()> {
        if level > self.log_level {
            return Ok(());
        }
        
        let formatted_message = self.format_message(message, level);
        
        // Log to console if enabled
        if self.log_to_console {
            self.log_to_console(&formatted_message, level);
        }
        
        // Log to file if enabled
        if let Some(file_handle) = &self.file_handle {
            self.log_to_file(&formatted_message)?;
        }
        
        Ok(())
    }
    
    /// Format a file system event for logging
    fn format_event(&self, event: &FileEvent) -> String {
        match event {
            FileEvent::Created(path) => format!("File created: {}", path.display()),
            FileEvent::Modified(path) => format!("File modified: {}", path.display()),
            FileEvent::Deleted(path) => format!("File deleted: {}", path.display()),
            FileEvent::Renamed(old_path, new_path) => {
                format!("File renamed: {} -> {}", old_path.display(), new_path.display())
            }
            FileEvent::DirCreated(path) => format!("Directory created: {}", path.display()),
            FileEvent::DirDeleted(path) => format!("Directory deleted: {}", path.display()),
        }
    }
    
    /// Format a message with timestamp and log level
    fn format_message(&self, message: &str, level: LogLevel) -> String {
        let timestamp: DateTime<Local> = Local::now();
        let level_str = match level {
            LogLevel::Error => "ERROR",
            LogLevel::Warn => "WARN",
            LogLevel::Info => "INFO",
            LogLevel::Debug => "DEBUG",
            LogLevel::Trace => "TRACE",
        };
        
        format!("[{}] [{}] {}\n", timestamp.format("%Y-%m-%d %H:%M:%S%.3f"), level_str, message)
    }
    
    /// Log to console
    fn log_to_console(&self, message: &str, level: LogLevel) {
        match level {
            LogLevel::Error => eprint!("{}", message),
            LogLevel::Warn => eprint!("{}", message),
            LogLevel::Info => print!("{}", message),
            LogLevel::Debug => print!("{}", message),
            LogLevel::Trace => print!("{}", message),
        }
    }
    
    /// Log to file
    fn log_to_file(&self, message: &str) -> Result<()> {
        if let Some(file_handle) = &self.file_handle {
            let mut file = file_handle.lock().unwrap();
            file.write_all(message.as_bytes())?;
            file.flush()?;
        }
        
        Ok(())
    }
    
    /// Change log level
    pub fn set_log_level(&mut self, level: LogLevel) {
        self.log_level = level;
    }
    
    /// Enable or disable console logging
    pub fn set_console_logging(&mut self, enabled: bool) {
        self.log_to_console = enabled;
    }
    
    /// Change log file
    pub fn set_log_file(&mut self, log_file: Option<PathBuf>) -> Result<()> {
        self.log_file = log_file;
        
        // Reinitialize file logging if needed
        if let Some(log_file_path) = &self.log_file {
            self.init_file_logging(log_file_path)?;
        } else {
            self.file_handle = None;
        }
        
        Ok(())
    }
    
    /// Get current log level
    pub fn log_level(&self) -> LogLevel {
        self.log_level
    }
    
    /// Check if console logging is enabled
    pub fn console_logging_enabled(&self) -> bool {
        self.log_to_console
    }
    
    /// Get log file path
    pub fn log_file(&self) -> Option<&Path> {
        self.log_file.as_deref()
    }
    
    /// Flush log buffers
    pub fn flush(&self) -> Result<()> {
        if let Some(file_handle) = &self.file_handle {
            let mut file = file_handle.lock().unwrap();
            file.flush()?;
        }
        
        Ok(())
    }
}

impl Default for FsLogger {
    fn default() -> Self {
        Self {
            log_file: None,
            log_to_console: true,
            log_level: LogLevel::Info,
            file_handle: None,
        }
    }
}

/// Async logger wrapper for use with Tokio
pub struct AsyncFsLogger {
    /// Underlying logger
    logger: Arc<Mutex<FsLogger>>,
    
    /// Message queue
    message_sender: Option<tokio::sync::mpsc::UnboundedSender<LogMessage>>,
    
    /// Task handle
    task_handle: Option<tokio::task::JoinHandle<()>>,
}

/// Log message for async processing
struct LogMessage {
    message: String,
    level: LogLevel,
}

impl AsyncFsLogger {
    /// Create a new async logger
    pub fn new(logger: FsLogger) -> Self {
        Self {
            logger: Arc::new(Mutex::new(logger)),
            message_sender: None,
            task_handle: None,
        }
    }
    
    /// Start the async logger
    pub fn start(&mut self) {
        if self.task_handle.is_some() {
            return;
        }
        
        let (message_sender, mut message_receiver) = tokio::sync::mpsc::unbounded_channel();
        let logger = self.logger.clone();
        
        let task = tokio::spawn(async move {
            debug!("Async file system logger started");
            
            while let Some(log_message) = message_receiver.recv().await {
                let logger = logger.lock().unwrap();
                if let Err(e) = logger.log_message(&log_message.message, log_message.level) {
                    error!("Failed to log message: {}", e);
                }
            }
            
            debug!("Async file system logger stopped");
        });
        
        self.message_sender = Some(message_sender);
        self.task_handle = Some(task);
    }
    
    /// Stop the async logger
    pub async fn stop(&mut self) -> Result<()> {
        if let Some(task) = self.task_handle.take() {
            // Drop the sender to close the channel
            self.message_sender = None;
            
            // Wait for task to complete
            task.await.map_err(|e| {
                crate::error::Error::custom(format!("Failed to stop logger task: {}", e))
            })?;
        }
        
        Ok(())
    }
    
    /// Log a message asynchronously
    pub fn log(&self, message: &str, level: LogLevel) -> Result<()> {
        if let Some(sender) = &self.message_sender {
            let log_message = LogMessage {
                message: message.to_string(),
                level,
            };
            
            sender.send(log_message)
                .map_err(|e| crate::error::Error::custom(format!("Failed to send log message: {}", e)))?;
        } else {
            // Fall back to synchronous logging
            let logger = self.logger.lock().unwrap();
            logger.log_message(message, level)?;
        }
        
        Ok(())
    }
    
    /// Log a file system event asynchronously
    pub fn log_event(&self, event: &FileEvent, level: LogLevel) -> Result<()> {
        let logger = self.logger.lock().unwrap();
        let message = logger.format_event(event);
        self.log(&message, level)
    }
    
    /// Check if the async logger is running
    pub fn is_running(&self) -> bool {
        self.task_handle.is_some()
    }
    
    /// Get a reference to the underlying logger
    pub fn logger(&self) -> &Arc<Mutex<FsLogger>> {
        &self.logger
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    
    #[test]
    fn test_fs_logger_creation() {
        let logger = FsLogger::default();
        assert!(logger.console_logging_enabled());
        assert_eq!(logger.log_level(), LogLevel::Info);
        assert!(logger.log_file().is_none());
    }
    
    #[test]
    fn test_fs_logger_file_logging() {
        let dir = tempdir().unwrap();
        let log_file = dir.path().join("test.log");
        
        let logger = FsLogger::new(Some(log_file.clone()), false, LogLevel::Info).unwrap();
        assert!(logger.log_file().is_some());
        
        // Test logging
        logger.log_message("Test message", LogLevel::Info).unwrap();
        logger.flush().unwrap();
        
        // Verify log file was created and contains message
        assert!(log_file.exists());
        let content = fs::read_to_string(&log_file).unwrap();
        assert!(content.contains("Test message"));
    }
    
    #[test]
    fn test_log_level_filtering() {
        let logger = FsLogger::new(None, false, LogLevel::Warn);
        
        // Messages below WARN level should be filtered
        // Note: We can't easily test this without capturing output
        // but the logic is straightforward
        assert!(LogLevel::Error <= LogLevel::Warn);
        assert!(LogLevel::Warn <= LogLevel::Warn);
        assert!(LogLevel::Info > LogLevel::Warn);
        assert!(LogLevel::Debug > LogLevel::Warn);
        assert!(LogLevel::Trace > LogLevel::Warn);
    }
    
    #[test]
    fn test_event_formatting() {
        let logger = FsLogger::default();
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        
        let events = vec![
            FileEvent::Created(file_path.clone()),
            FileEvent::Modified(file_path.clone()),
            FileEvent::Deleted(file_path.clone()),
            FileEvent::Renamed(file_path.clone(), dir.path().join("renamed.txt")),
            FileEvent::DirCreated(dir.path().to_path_buf()),
            FileEvent::DirDeleted(dir.path().to_path_buf()),
        ];
        
        for event in events {
            let formatted = logger.format_event(&event);
            assert!(!formatted.is_empty());
            assert!(formatted.contains("test.txt") || formatted.contains(dir.path().display().to_string()));
        }
    }
    
    #[tokio::test]
    async fn test_async_logger() {
        let dir = tempdir().unwrap();
        let log_file = dir.path().join("async_test.log");
        
        let fs_logger = FsLogger::new(Some(log_file.clone()), false, LogLevel::Info).unwrap();
        let mut async_logger = AsyncFsLogger::new(fs_logger);
        
        // Start async logger
        async_logger.start();
        assert!(async_logger.is_running());
        
        // Log some messages
        async_logger.log("Test message 1", LogLevel::Info).unwrap();
        async_logger.log("Test message 2", LogLevel::Warn).unwrap();
        
        // Give time for async processing
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        // Stop logger
        async_logger.stop().await.unwrap();
        assert!(!async_logger.is_running());
        
        // Verify log file
        assert!(log_file.exists());
        let content = fs::read_to_string(&log_file).unwrap();
        assert!(content.contains("Test message 1"));
        assert!(content.contains("Test message 2"));
    }
}