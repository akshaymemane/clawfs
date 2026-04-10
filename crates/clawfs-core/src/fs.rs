//! File system utilities for ClawFS

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

pub mod watcher;
pub mod debouncer;
pub mod logger;

// Re-export watcher types
pub use watcher::{FileSystemWatcher, AsyncFileSystemWatcher, WatcherConfig};
pub use debouncer::{EventDebouncer, AsyncEventDebouncer};
pub use logger::{FsLogger, AsyncFsLogger, LogLevel};

/// File system utilities
#[derive(Debug, Clone)]
pub struct FileSystem;

impl FileSystem {
    /// Check if a path exists
    pub fn exists(path: &Path) -> bool {
        path.exists()
    }

    /// Check if a path is a directory
    pub fn is_dir(path: &Path) -> bool {
        path.is_dir()
    }

    /// Check if a path is a file
    pub fn is_file(path: &Path) -> bool {
        path.is_file()
    }

    /// Check if a path is a symbolic link
    pub fn is_symlink(path: &Path) -> bool {
        path.is_symlink()
    }

    /// Get file size in bytes
    pub fn file_size(path: &Path) -> Result<u64> {
        std::fs::metadata(path)
            .map(|m| m.len())
            .map_err(|e| Error::filesystem(format!("Failed to get file size: {}", e)))
    }

    /// Get file modification time
    pub fn modified_time(path: &Path) -> Result<std::time::SystemTime> {
        std::fs::metadata(path)
            .map(|m| m.modified())
            .map_err(|e| Error::filesystem(format!("Failed to get modification time: {}", e)))?
            .map_err(|e| Error::filesystem(format!("Failed to get modification time: {}", e)))
    }

    /// Get file creation time (if supported)
    pub fn creation_time(path: &Path) -> Result<Option<std::time::SystemTime>> {
        std::fs::metadata(path)
            .map(|m| m.created().ok())
            .map_err(|e| Error::filesystem(format!("Failed to get creation time: {}", e)))
    }

    /// Get file permissions
    pub fn permissions(path: &Path) -> Result<std::fs::Permissions> {
        std::fs::metadata(path)
            .map(|m| m.permissions())
            .map_err(|e| Error::filesystem(format!("Failed to get permissions: {}", e)))
    }

    /// Check if file is readable
    pub fn is_readable(path: &Path) -> bool {
        std::fs::File::open(path).is_ok()
    }

    /// Check if file is writable
    pub fn is_writable(path: &Path) -> bool {
        if path.exists() {
            std::fs::OpenOptions::new()
                .write(true)
                .open(path)
                .is_ok()
        } else {
            // Check if parent directory is writable
            if let Some(parent) = path.parent() {
                parent.is_dir() && Self::is_writable(parent)
            } else {
                false
            }
        }
    }

    /// Check if file is executable
    pub fn is_executable(path: &Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(path)
                .map(|m| m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
        }
        #[cfg(not(unix))]
        {
            // On Windows, check file extension
            path.extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| {
                    let ext_lower = ext.to_lowercase();
                    ext_lower == "exe"
                        || ext_lower == "bat"
                        || ext_lower == "cmd"
                        || ext_lower == "ps1"
                        || ext_lower == "sh"
                })
                .unwrap_or(false)
        }
    }

    /// Get file extension
    pub fn extension(path: &Path) -> Option<String> {
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_lowercase())
    }

    /// Get file name without extension
    pub fn stem(path: &Path) -> Option<String> {
        path.file_stem()
            .and_then(|stem| stem.to_str())
            .map(|s| s.to_string())
    }

    /// Get file name with extension
    pub fn file_name(path: &Path) -> Option<String> {
        path.file_name()
            .and_then(|name| name.to_str())
            .map(|s| s.to_string())
    }

    /// Get parent directory
    pub fn parent(path: &Path) -> Option<PathBuf> {
        path.parent().map(|p| p.to_path_buf())
    }

    /// Normalize a path (resolve . and .. components)
    pub fn normalize(path: &Path) -> Result<PathBuf> {
        let canonical = path.canonicalize()
            .map_err(|e| Error::filesystem(format!("Failed to canonicalize path: {}", e)))?;
        Ok(canonical)
    }

    /// Get relative path from base
    pub fn relative_path(path: &Path, base: &Path) -> Result<PathBuf> {
        pathdiff::diff_paths(path, base)
            .ok_or_else(|| Error::path("Failed to compute relative path"))
    }

    /// Get absolute path
    pub fn absolute_path(path: &Path) -> Result<PathBuf> {
        if path.is_absolute() {
            Ok(path.to_path_buf())
        } else {
            std::env::current_dir()
                .map(|cwd| cwd.join(path))
                .map_err(|e| Error::filesystem(format!("Failed to get current directory: {}", e)))
        }
    }

    /// Expand tilde in path
    pub fn expand_tilde(path: &Path) -> PathBuf {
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

    /// Create directory (including parents)
    pub fn create_dir_all(path: &Path) -> Result<()> {
        std::fs::create_dir_all(path)
            .map_err(|e| Error::filesystem(format!("Failed to create directory: {}", e)))
    }

    /// Remove directory (recursive)
    pub fn remove_dir_all(path: &Path) -> Result<()> {
        if path.is_dir() {
            std::fs::remove_dir_all(path)
                .map_err(|e| Error::filesystem(format!("Failed to remove directory: {}", e)))
        } else {
            Err(Error::filesystem("Path is not a directory"))
        }
    }

    /// Remove file
    pub fn remove_file(path: &Path) -> Result<()> {
        if path.is_file() {
            std::fs::remove_file(path)
                .map_err(|e| Error::filesystem(format!("Failed to remove file: {}", e)))
        } else {
            Err(Error::filesystem("Path is not a file"))
        }
    }

    /// Copy file
    pub fn copy_file(src: &Path, dst: &Path) -> Result<u64> {
        std::fs::copy(src, dst)
            .map_err(|e| Error::filesystem(format!("Failed to copy file: {}", e)))
    }

    /// Move/rename file
    pub fn rename_file(src: &Path, dst: &Path) -> Result<()> {
        std::fs::rename(src, dst)
            .map_err(|e| Error::filesystem(format!("Failed to rename file: {}", e)))
    }

    /// Create symbolic link
    #[cfg(unix)]
    pub fn symlink_file(src: &Path, dst: &Path) -> Result<()> {
        std::os::unix::fs::symlink(src, dst)
            .map_err(|e| Error::filesystem(format!("Failed to create symlink: {}", e)))
    }

    /// Create symbolic link (Windows)
    #[cfg(windows)]
    pub fn symlink_file(src: &Path, dst: &Path) -> Result<()> {
        std::os::windows::fs::symlink_file(src, dst)
            .map_err(|e| Error::filesystem(format!("Failed to create symlink: {}", e)))
    }

    /// Read file contents as string
    pub fn read_to_string(path: &Path) -> Result<String> {
        std::fs::read_to_string(path)
            .map_err(|e| Error::filesystem(format!("Failed to read file: {}", e)))
    }

    /// Read file contents as bytes
    pub fn read_to_bytes(path: &Path) -> Result<Vec<u8>> {
        std::fs::read(path)
            .map_err(|e| Error::filesystem(format!("Failed to read file: {}", e)))
    }

    /// Write string to file
    pub fn write_string(path: &Path, content: &str) -> Result<()> {
        std::fs::write(path, content)
            .map_err(|e| Error::filesystem(format!("Failed to write file: {}", e)))
    }

    /// Write bytes to file
    pub fn write_bytes(path: &Path, content: &[u8]) -> Result<()> {
        std::fs::write(path, content)
            .map_err(|e| Error::filesystem(format!("Failed to write file: {}", e)))
    }

    /// List directory contents
    pub fn list_dir(path: &Path) -> Result<Vec<PathBuf>> {
        let entries = std::fs::read_dir(path)
            .map_err(|e| Error::filesystem(format!("Failed to read directory: {}", e)))?;
        
        let mut files = Vec::new();
        for entry in entries {
            match entry {
                Ok(entry) => files.push(entry.path()),
                Err(e) => return Err(Error::filesystem(format!("Failed to read directory entry: {}", e))),
            }
        }
        
        Ok(files)
    }

    /// List directory contents recursively
    pub fn list_dir_recursive(path: &Path) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        let walker = walkdir::WalkDir::new(path);
        
        for entry in walker {
            match entry {
                Ok(entry) => files.push(entry.path().to_path_buf()),
                Err(e) => return Err(Error::filesystem(format!("Failed to walk directory: {}", e))),
            }
        }
        
        Ok(files)
    }

    /// Get disk usage for path
    pub fn disk_usage(path: &Path) -> Result<u64> {
        if path.is_file() {
            Self::file_size(path)
        } else if path.is_dir() {
            let mut total = 0;
            let entries = Self::list_dir_recursive(path)?;
            
            for entry in entries {
                if entry.is_file() {
                    total += Self::file_size(&entry)?;
                }
            }
            
            Ok(total)
        } else {
            Err(Error::filesystem("Path does not exist"))
        }
    }

    /// Check if path matches any of the glob patterns
    pub fn matches_glob_patterns(path: &Path, patterns: &[String]) -> bool {
        for pattern in patterns {
            if let Ok(matcher) = glob::Pattern::new(pattern) {
                if let Some(path_str) = path.to_str() {
                    if matcher.matches(path_str) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Check if path should be excluded based on patterns
    pub fn should_exclude(path: &Path, exclude_patterns: &[String], exclude_dirs: &[PathBuf]) -> bool {
        // Check directory exclusions
        for exclude_dir in exclude_dirs {
            if path.starts_with(exclude_dir) {
                return true;
            }
        }
        
        // Check pattern exclusions
        Self::matches_glob_patterns(path, exclude_patterns)
    }
}