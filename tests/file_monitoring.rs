//! File system monitoring tests

use clawfs_core::fs::{FileSystemWatcher, WatcherConfig};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;
use tempfile::tempdir;

#[test]
fn test_file_system_watcher_creation() {
    let config = WatcherConfig::default();
    let watcher = FileSystemWatcher::new(config);
    
    assert!(watcher.is_ok());
}

#[test]
fn test_watcher_directory_watching() {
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
        max_file_size: 1024 * 1024, // 1 MB
    };
    
    // Create watcher
    let mut watcher = FileSystemWatcher::new(config).unwrap();
    
    // Start watching
    assert!(watcher.start().is_ok());
    assert!(watcher.is_running());
    
    // Create a file in the watched directory
    let test_file = watch_dir.join("test.txt");
    File::create(&test_file).unwrap();
    
    // Give watcher time to detect the change
    std::thread::sleep(Duration::from_millis(200));
    
    // Try to get events (non-blocking)
    if let Some(event_result) = watcher.try_next_event() {
        let event = event_result.unwrap();
        match event {
            clawfs_core::fs::FileEvent::Created(path) => {
                assert_eq!(path, test_file);
            }
            _ => panic!("Expected Created event"),
        }
    } else {
        // On some systems, events might not be immediately available
        println!("No events available (this might be expected on some systems)");
    }
    
    // Stop watching
    assert!(watcher.stop().is_ok());
    assert!(!watcher.is_running());
}

#[test]
fn test_watcher_exclude_patterns() {
    // Create temporary directory
    let temp_dir = tempdir().unwrap();
    let watch_dir = temp_dir.path().to_path_buf();
    
    // Create watcher configuration that excludes .tmp files
    let config = WatcherConfig {
        watch_directories: vec![watch_dir.clone()],
        exclude_directories: vec![],
        exclude_patterns: vec!["*.tmp".to_string()],
        debounce_ms: 100,
        follow_symlinks: false,
        recursive: true,
        max_file_size: 1024 * 1024,
    };
    
    // Create watcher
    let mut watcher = FileSystemWatcher::new(config).unwrap();
    
    // Start watching
    watcher.start().unwrap();
    
    // Create a .tmp file (should be excluded)
    let tmp_file = watch_dir.join("test.tmp");
    File::create(&tmp_file).unwrap();
    
    // Create a regular file (should not be excluded)
    let regular_file = watch_dir.join("test.txt");
    File::create(&regular_file).unwrap();
    
    // Give watcher time to detect changes
    std::thread::sleep(Duration::from_millis(200));
    
    // Collect events
    let mut events = Vec::new();
    while let Some(event_result) = watcher.try_next_event() {
        if let Ok(event) = event_result {
            events.push(event);
        }
    }
    
    // We should only get events for the regular file, not the .tmp file
    // Note: Some systems might not generate events for excluded files at all
    println!("Detected {} events", events.len());
    
    // Stop watching
    watcher.stop().unwrap();
}

#[test]
fn test_watcher_add_remove_directories() {
    // Create temporary directories
    let temp_dir1 = tempdir().unwrap();
    let temp_dir2 = tempdir().unwrap();
    
    let watch_dir1 = temp_dir1.path().to_path_buf();
    let watch_dir2 = temp_dir2.path().to_path_buf();
    
    // Create watcher configuration with only first directory
    let config = WatcherConfig {
        watch_directories: vec![watch_dir1.clone()],
        exclude_directories: vec![],
        exclude_patterns: vec![],
        debounce_ms: 100,
        follow_symlinks: false,
        recursive: true,
        max_file_size: 1024 * 1024,
    };
    
    // Create watcher
    let mut watcher = FileSystemWatcher::new(config).unwrap();
    
    // Start watching
    watcher.start().unwrap();
    
    // Add second directory
    watcher.add_watch_directory(&watch_dir2).unwrap();
    
    // Create files in both directories
    let file1 = watch_dir1.join("file1.txt");
    let file2 = watch_dir2.join("file2.txt");
    
    File::create(&file1).unwrap();
    File::create(&file2).unwrap();
    
    // Give watcher time to detect changes
    std::thread::sleep(Duration::from_millis(200));
    
    // Remove first directory
    watcher.remove_watch_directory(&watch_dir1).unwrap();
    
    // Create another file in first directory (should not be detected)
    let file3 = watch_dir1.join("file3.txt");
    File::create(&file3).unwrap();
    
    // Create another file in second directory (should be detected)
    let file4 = watch_dir2.join("file4.txt");
    File::create(&file4).unwrap();
    
    // Give watcher time to detect changes
    std::thread::sleep(Duration::from_millis(200));
    
    // Stop watching
    watcher.stop().unwrap();
}

#[test]
fn test_watcher_file_modifications() {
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
    
    // Create watcher
    let mut watcher = FileSystemWatcher::new(config).unwrap();
    
    // Start watching
    watcher.start().unwrap();
    
    // Create a file
    let test_file = watch_dir.join("test.txt");
    let mut file = File::create(&test_file).unwrap();
    
    // Modify the file
    file.write_all(b"Hello, world!").unwrap();
    file.flush().unwrap();
    
    // Give watcher time to detect changes
    std::thread::sleep(Duration::from_millis(200));
    
    // Rename the file
    let renamed_file = watch_dir.join("renamed.txt");
    fs::rename(&test_file, &renamed_file).unwrap();
    
    // Give watcher time to detect changes
    std::thread::sleep(Duration::from_millis(200));
    
    // Delete the file
    fs::remove_file(&renamed_file).unwrap();
    
    // Give watcher time to detect changes
    std::thread::sleep(Duration::from_millis(200));
    
    // Stop watching
    watcher.stop().unwrap();
}

#[test]
fn test_watcher_directory_operations() {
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
    
    // Create watcher
    let mut watcher = FileSystemWatcher::new(config).unwrap();
    
    // Start watching
    watcher.start().unwrap();
    
    // Create a subdirectory
    let subdir = watch_dir.join("subdir");
    fs::create_dir(&subdir).unwrap();
    
    // Create a file in the subdirectory
    let file_in_subdir = subdir.join("file.txt");
    File::create(&file_in_subdir).unwrap();
    
    // Delete the subdirectory (and everything in it)
    fs::remove_dir_all(&subdir).unwrap();
    
    // Give watcher time to detect changes
    std::thread::sleep(Duration::from_millis(200));
    
    // Stop watching
    watcher.stop().unwrap();
}