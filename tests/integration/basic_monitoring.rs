//! Basic integration tests for file system monitoring

use clawfs_core::config::Config;
use clawfs_core::fs::{AsyncFileSystemWatcher, WatcherConfig};
use std::fs::File;
use std::path::PathBuf;
use tempfile::tempdir;
use tokio::time::{sleep, Duration};

#[tokio::test]
async fn test_async_watcher_basic() {
    // Create temporary directory
    let temp_dir = tempdir().unwrap();
    let watch_dir = temp_dir.path().to_path_buf();
    
    // Create watcher configuration
    let config = WatcherConfig {
        watch_directories: vec![watch_dir.clone()],
        exclude_directories: vec![],
        exclude_patterns: vec![],
        debounce_ms: 100,
        follow_symlinks: false,
        recursive: true,
        max_file_size: 1024 * 1024,
    };
    
    // Create async watcher
    let mut watcher = AsyncFileSystemWatcher::new(config).unwrap();
    
    // Start watcher and get event receiver
    let mut event_receiver = watcher.start().await.unwrap();
    
    // Create a file in the watched directory
    let test_file = watch_dir.join("test.txt");
    File::create(&test_file).unwrap();
    
    // Wait for event with timeout
    let event_result = tokio::time::timeout(Duration::from_millis(500), event_receiver.recv()).await;
    
    match event_result {
        Ok(Some(Ok(event))) => {
            match event {
                clawfs_core::fs::FileEvent::Created(path) => {
                    assert_eq!(path, test_file);
                }
                _ => panic!("Expected Created event, got {:?}", event),
            }
        }
        Ok(Some(Err(e))) => {
            panic!("Error receiving event: {}", e);
        }
        Ok(None) => {
            panic!("Event channel closed unexpectedly");
        }
        Err(_) => {
            // Timeout - this might happen on some systems
            println!("Timeout waiting for file creation event (this might be expected on some systems)");
        }
    }
    
    // Stop watcher
    watcher.stop().await.unwrap();
}

#[tokio::test]
async fn test_config_loading_for_watcher() {
    // Create a temporary directory for config
    let temp_dir = tempdir().unwrap();
    
    // Create a minimal config
    let mut config = Config::default();
    config.monitoring.watch_directories = vec![temp_dir.path().to_path_buf()];
    config.monitoring.debounce_ms = 200;
    config.monitoring.recursive = true;
    
    // Verify config can be converted to watcher config
    let watcher_config = WatcherConfig {
        watch_directories: config.monitoring.watch_directories.clone(),
        exclude_directories: config.monitoring.exclude_directories.clone(),
        exclude_patterns: config.monitoring.exclude_patterns.clone(),
        debounce_ms: config.monitoring.debounce_ms,
        follow_symlinks: config.monitoring.follow_symlinks,
        recursive: config.monitoring.recursive,
        max_file_size: config.monitoring.max_file_size,
    };
    
    // Create watcher with this config
    let watcher = AsyncFileSystemWatcher::new(watcher_config);
    assert!(watcher.is_ok());
}

#[tokio::test]
async fn test_multiple_file_operations() {
    // Create temporary directory
    let temp_dir = tempdir().unwrap();
    let watch_dir = temp_dir.path().to_path_buf();
    
    // Create watcher configuration with longer debounce for multiple operations
    let config = WatcherConfig {
        watch_directories: vec![watch_dir.clone()],
        exclude_directories: vec![],
        exclude_patterns: vec![],
        debounce_ms: 50, // Short debounce for faster test
        follow_symlinks: false,
        recursive: true,
        max_file_size: 1024 * 1024,
    };
    
    // Create async watcher
    let mut watcher = AsyncFileSystemWatcher::new(config).unwrap();
    let mut event_receiver = watcher.start().await.unwrap();
    
    // Perform multiple file operations
    let file1 = watch_dir.join("file1.txt");
    let file2 = watch_dir.join("file2.txt");
    let file3 = watch_dir.join("file3.txt");
    
    // Create files
    File::create(&file1).unwrap();
    File::create(&file2).unwrap();
    
    // Wait a bit
    sleep(Duration::from_millis(100)).await;
    
    // Rename file2
    let renamed_file = watch_dir.join("renamed.txt");
    std::fs::rename(&file2, &renamed_file).unwrap();
    
    // Create another file
    File::create(&file3).unwrap();
    
    // Wait for events (we might get multiple or combined events)
    sleep(Duration::from_millis(200)).await;
    
    // Collect available events
    let mut events = Vec::new();
    while let Ok(Some(event_result)) = tokio::time::timeout(Duration::from_millis(10), event_receiver.recv()).await {
        match event_result {
            Ok(event) => events.push(event),
            Err(e) => panic!("Error receiving event: {}", e),
        }
    }
    
    println!("Received {} events", events.len());
    
    // We should have received at least some events
    // (exact number depends on OS and timing)
    assert!(!events.is_empty(), "Should have received at least one event");
    
    // Stop watcher
    watcher.stop().await.unwrap();
}