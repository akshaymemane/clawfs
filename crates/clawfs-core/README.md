# ClawFS Core

Core library for ClawFS AI file organizer.

## Features

- Configuration management
- Error types and handling
- File system utilities
- Common data structures
- Utility functions

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
clawfs-core = { path = "../clawfs-core" }
```

## Example

```rust
use clawfs_core::prelude::*;

fn main() -> Result<()> {
    // Load configuration
    let config_path = Config::default_config_path();
    let config = Config::load_from_file(&config_path)?;
    
    // Use file system utilities
    let path = PathBuf::from("/path/to/file.txt");
    if FileSystem::exists(&path) {
        let size = FileSystem::file_size(&path)?;
        println!("File size: {}", Utils::format_file_size(size));
    }
    
    Ok(())
}
```

## License

Apache 2.0 OR MIT