//! Utility functions for ClawFS

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::error::{Error, Result};

/// Utility functions
#[derive(Debug, Clone)]
pub struct Utils;

impl Utils {
    /// Format file size in human-readable format
    pub fn format_file_size(bytes: u64) -> String {
        const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
        
        if bytes == 0 {
            return "0 B".to_string();
        }
        
        let base = 1024_f64;
        let bytes_f64 = bytes as f64;
        let exponent = (bytes_f64.log10() / base.log10()).floor() as usize;
        let exponent = exponent.min(UNITS.len() - 1);
        
        let size = bytes_f64 / base.powi(exponent as i32);
        
        if exponent == 0 {
            format!("{} {}", bytes, UNITS[exponent])
        } else {
            format!("{:.2} {}", size, UNITS[exponent])
        }
    }
    
    /// Format duration in human-readable format
    pub fn format_duration(duration: Duration) -> String {
        let secs = duration.as_secs();
        
        if secs == 0 {
            return "0s".to_string();
        }
        
        let days = secs / 86400;
        let hours = (secs % 86400) / 3600;
        let minutes = (secs % 3600) / 60;
        let seconds = secs % 60;
        
        let mut parts = Vec::new();
        
        if days > 0 {
            parts.push(format!("{}d", days));
        }
        if hours > 0 {
            parts.push(format!("{}h", hours));
        }
        if minutes > 0 {
            parts.push(format!("{}m", minutes));
        }
        if seconds > 0 || parts.is_empty() {
            parts.push(format!("{}s", seconds));
        }
        
        parts.join(" ")
    }
    
    /// Format time ago (e.g., "2 hours ago")
    pub fn format_time_ago(time: SystemTime) -> String {
        let now = SystemTime::now();
        
        match now.duration_since(time) {
            Ok(duration) => {
                let secs = duration.as_secs();
                
                if secs < 60 {
                    "just now".to_string()
                } else if secs < 3600 {
                    let minutes = secs / 60;
                    format!("{} minute{} ago", minutes, if minutes > 1 { "s" } else { "" })
                } else if secs < 86400 {
                    let hours = secs / 3600;
                    format!("{} hour{} ago", hours, if hours > 1 { "s" } else { "" })
                } else if secs < 2592000 {
                    let days = secs / 86400;
                    format!("{} day{} ago", days, if days > 1 { "s" } else { "" })
                } else if secs < 31536000 {
                    let months = secs / 2592000;
                    format!("{} month{} ago", months, if months > 1 { "s" } else { "" })
                } else {
                    let years = secs / 31536000;
                    format!("{} year{} ago", years, if years > 1 { "s" } else { "" })
                }
            }
            Err(_) => "in the future".to_string(),
        }
    }
    
    /// Calculate file hash (SHA-256)
    pub fn calculate_file_hash(path: &Path) -> Result<String> {
        use sha2::{Sha256, Digest};
        
        let content = std::fs::read(path)
            .map_err(|e| Error::filesystem(format!("Failed to read file for hashing: {}", e)))?;
        
        let mut hasher = Sha256::new();
        hasher.update(&content);
        let result = hasher.finalize();
        
        Ok(format!("{:x}", result))
    }
    
    /// Calculate directory hash (combined hash of all files)
    pub fn calculate_directory_hash(path: &Path) -> Result<String> {
        use sha2::{Sha256, Digest};
        
        let mut hasher = Sha256::new();
        
        let entries = walkdir::WalkDir::new(path)
            .sort_by(|a, b| a.file_name().cmp(b.file_name()));
        
        for entry in entries {
            let entry = entry.map_err(|e| Error::filesystem(format!("Failed to walk directory: {}", e)))?;
            
            if entry.file_type().is_file() {
                let file_path = entry.path();
                let file_hash = Self::calculate_file_hash(file_path)?;
                hasher.update(file_hash.as_bytes());
            }
        }
        
        let result = hasher.finalize();
        Ok(format!("{:x}", result))
    }
    
    /// Generate unique filename to avoid conflicts
    pub fn generate_unique_filename(path: &Path) -> PathBuf {
        if !path.exists() {
            return path.to_path_buf();
        }
        
        let mut counter = 1;
        let mut new_path = path.to_path_buf();
        
        while new_path.exists() {
            let stem = path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("file");
            let extension = path.extension()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            
            let new_filename = if extension.is_empty() {
                format!("{} ({})", stem, counter)
            } else {
                format!("{} ({}).{}", stem, counter, extension)
            };
            
            new_path = path.with_file_name(new_filename);
            counter += 1;
        }
        
        new_path
    }
    
    /// Sanitize filename (remove invalid characters)
    pub fn sanitize_filename(filename: &str) -> String {
        // Characters not allowed in filenames on most systems
        let invalid_chars = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
        
        let mut sanitized = String::new();
        for c in filename.chars() {
            if invalid_chars.contains(&c) {
                sanitized.push('_');
            } else {
                sanitized.push(c);
            }
        }
        
        // Remove leading/trailing spaces and dots
        sanitized = sanitized.trim_matches(|c: char| c.is_whitespace() || c == '.').to_string();
        
        // Ensure filename is not empty
        if sanitized.is_empty() {
            sanitized = "unnamed".to_string();
        }
        
        sanitized
    }
    
    /// Get file MIME type
    pub fn get_mime_type(path: &Path) -> Result<String> {
        let mime = infer::get_from_path(path)
            .map_err(|e| Error::filesystem(format!("Failed to get MIME type: {}", e)))?
            .map(|t| t.mime_type().to_string())
            .unwrap_or_else(|| "application/octet-stream".to_string());
        
        Ok(mime)
    }
    
    /// Check if file is text-based
    pub fn is_text_file(path: &Path) -> Result<bool> {
        let mime = Self::get_mime_type(path)?;
        
        Ok(mime.starts_with("text/") ||
           mime == "application/json" ||
           mime == "application/xml" ||
           mime == "application/javascript" ||
           mime == "application/typescript" ||
           mime == "application/x-sh" ||
           mime == "application/x-python" ||
           mime == "application/x-rust" ||
           mime == "application/x-java" ||
           mime == "application/x-c" ||
           mime == "application/x-c++" ||
           mime == "application/x-csharp" ||
           mime == "application/x-php" ||
           mime == "application/x-ruby" ||
           mime == "application/x-go" ||
           mime == "application/x-swift" ||
           mime == "application/x-kotlin" ||
           mime == "application/x-dart" ||
           mime == "application/x-lua" ||
           mime == "application/x-perl" ||
           mime == "application/x-haskell" ||
           mime == "application/x-scala" ||
           mime == "application/x-clojure" ||
           mime == "application/x-elixir" ||
           mime == "application/x-erlang" ||
           mime == "application/x-markdown" ||
           mime == "application/x-yaml" ||
           mime == "application/x-toml" ||
           mime == "application/x-ini" ||
           mime == "application/x-csv" ||
           mime == "application/x-tsv")
    }
    
    /// Extract text from file (if text-based)
    pub fn extract_text_from_file(path: &Path, max_size: Option<usize>) -> Result<Option<String>> {
        if !Self::is_text_file(path)? {
            return Ok(None);
        }
        
        let content = std::fs::read_to_string(path)
            .map_err(|e| Error::filesystem(format!("Failed to read text file: {}", e)))?;
        
        let extracted = if let Some(max) = max_size {
            if content.len() > max {
                content.chars().take(max).collect()
            } else {
                content
            }
        } else {
            content
        };
        
        Ok(Some(extracted))
    }
    
    /// Compress data with gzip
    pub fn compress_gzip(data: &[u8]) -> Result<Vec<u8>> {
        use flate2::write::GzEncoder;
        use flate2::Compression;
        use std::io::Write;
        
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data)
            .map_err(|e| Error::internal(format!("Failed to compress data: {}", e)))?;
        
        encoder.finish()
            .map_err(|e| Error::internal(format!("Failed to finish compression: {}", e)))
    }
    
    /// Decompress gzip data
    pub fn decompress_gzip(data: &[u8]) -> Result<Vec<u8>> {
        use flate2::read::GzDecoder;
        use std::io::Read;
        
        let mut decoder = GzDecoder::new(data);
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed)
            .map_err(|e| Error::internal(format!("Failed to decompress data: {}", e)))?;
        
        Ok(decompressed)
    }
    
    /// Generate random string
    pub fn random_string(length: usize) -> String {
        use rand::Rng;
        
        const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
        let mut rng = rand::thread_rng();
        
        (0..length)
            .map(|_| {
                let idx = rng.gen_range(0..CHARSET.len());
                CHARSET[idx] as char
            })
            .collect()
    }
    
    /// Parse duration string (e.g., "1h30m", "2d", "3600s")
    pub fn parse_duration(duration_str: &str) -> Result<Duration> {
        let mut seconds = 0u64;
        let mut current_num = String::new();
        
        for c in duration_str.chars() {
            if c.is_ascii_digit() {
                current_num.push(c);
            } else {
                if current_num.is_empty() {
                    return Err(Error::validation("Invalid duration format"));
                }
                
                let num: u64 = current_num.parse()
                    .map_err(|e| Error::validation(format!("Invalid number in duration: {}", e)))?;
                
                match c {
                    's' => seconds += num,
                    'm' => seconds += num * 60,
                    'h' => seconds += num * 3600,
                    'd' => seconds += num * 86400,
                    'w' => seconds += num * 604800,
                    _ => return Err(Error::validation(format!("Invalid duration unit: {}", c))),
                }
                
                current_num.clear();
            }
        }
        
        // Handle case where string ends with a number (assume seconds)
        if !current_num.is_empty() {
            let num: u64 = current_num.parse()
                .map_err(|e| Error::validation(format!("Invalid number in duration: {}", e)))?;
            seconds += num;
        }
        
        Ok(Duration::from_secs(seconds))
    }
    
    /// Format bytes as hex string
    pub fn bytes_to_hex(bytes: &[u8]) -> String {
        bytes.iter()
            .map(|b| format!("{:02x}", b))
            .collect()
    }
    
    /// Parse hex string to bytes
    pub fn hex_to_bytes(hex: &str) -> Result<Vec<u8>> {
        if hex.len() % 2 != 0 {
            return Err(Error::validation("Hex string must have even length"));
        }
        
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16)
                .map_err(|e| Error::validation(format!("Invalid hex: {}", e))))
            .collect()
    }
    
    /// Calculate similarity between two strings (Levenshtein distance)
    pub fn string_similarity(a: &str, b: &str) -> f32 {
        if a.is_empty() && b.is_empty() {
            return 1.0;
        }
        
        let distance = levenshtein::levenshtein(a, b);
        let max_len = a.len().max(b.len());
        
        if max_len == 0 {
            1.0
        } else {
            1.0 - (distance as f32 / max_len as f32)
        }
    }
    
    /// Truncate string with ellipsis
    pub fn truncate_string(s: &str, max_len: usize) -> String {
        if s.len() <= max_len {
            return s.to_string();
        }
        
        if max_len <= 3 {
            return "...".chars().take(max_len).collect();
        }
        
        let trunc_len = max_len - 3;
        format!("{}...", &s[..trunc_len])
    }
    
    /// Join path components safely
    pub fn join_paths(components: &[&str]) -> PathBuf {
        let mut path = PathBuf::new();
        for component in components {
            path.push(component);
        }
        path
    }
    
    /// Get temporary file path
    pub fn temp_file_path(prefix: &str, suffix: &str) -> PathBuf {
        let temp_dir = std::env::temp_dir();
        let filename = format!("{}_{}{}", prefix, Self::random_string(8), suffix);
        temp_dir.join(filename)
    }
    
    /// Get temporary directory path
    pub fn temp_dir_path(prefix: &str) -> PathBuf {
        let temp_dir = std::env::temp_dir();
        let dirname = format!("{}_{}", prefix, Self::random_string(8));
        temp_dir.join(dirname)
    }
}