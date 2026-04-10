# Getting Started with ClawFS

Welcome to ClawFS! This guide will help you get started with installing and using ClawFS to organize your files.

## Installation

### Prerequisites

Before installing ClawFS, make sure you have:

1. **Rust 1.70+** - Install from [rustup.rs](https://rustup.rs/)
2. **Git** - For cloning the repository
3. **Build tools** - For your platform (gcc, make, etc.)

### Installation Methods

#### Method 1: From Source (Recommended)

```bash
# Clone the repository
git clone https://github.com/clawfs-org/clawfs.git
cd clawfs

# Build and install
cargo install --path crates/clawfs-cli

# Verify installation
clawfs --version
```

#### Method 2: Using Cargo

```bash
# Install directly from crates.io (when available)
cargo install clawfs
```

#### Method 3: Package Managers

**Linux (Debian/Ubuntu):**
```bash
# Download .deb package from releases
sudo dpkg -i clawfs_*.deb
```

**macOS:**
```bash
# Homebrew (coming soon)
brew install clawfs
```

**Windows:**
```powershell
# Chocolatey (coming soon)
choco install clawfs
```

## Quick Start

### Step 1: Initialize Configuration

```bash
# Initialize ClawFS with default configuration
clawfs init

# Or specify a custom config path
clawfs init --config-path ~/.config/my-clawfs.toml
```

This will create:
- Configuration file at `~/.config/clawfs/config.toml`
- Data directory at `~/.local/share/clawfs`
- Cache directory at `~/.cache/clawfs`

### Step 2: Review Configuration

Open the configuration file to customize settings:

```bash
# View current configuration
clawfs config show

# Edit configuration in your default editor
clawfs config edit
```

### Step 3: Test File Analysis

```bash
# Analyze files in your Downloads folder
clawfs analyze ~/Downloads

# Get detailed analysis
clawfs analyze --detailed ~/Documents
```

### Step 4: Organize Files

```bash
# Dry run (see what would be organized)
clawfs organize --dry-run

# Actually organize files
clawfs organize

# Organize specific directories
clawfs organize --directories ~/Downloads ~/Desktop
```

### Step 5: Start Monitoring

```bash
# Start monitoring in foreground
clawfs watch

# Run as daemon in background
clawfs watch --daemon

# Watch specific directories
clawfs watch --watch ~/Projects --exclude node_modules
```

## Basic Configuration

### Default Configuration

After running `clawfs init`, you'll have a configuration file like this:

```toml
[general]
daemon_mode = false
log_level = "info"
data_dir = "~/.local/share/clawfs"
cache_dir = "~/.cache/clawfs"

[monitoring]
watch_directories = ["~/Documents", "~/Downloads"]
exclude_directories = ["node_modules", ".git", "target"]
exclude_patterns = ["*.tmp", "*.temp", ".*"]
debounce_ms = 1000
max_file_size = 10485760  # 10 MB

[organization]
mode = "suggest"
ask_for_confirmation = true
create_backups = true
conflict_resolution = "rename"

[ai]
provider = "local"
model = "clawfs-default"
prefer_local = true

[plugins]
enabled = ["code", "document", "image"]
auto_load = true
```

### Customizing Watch Directories

Edit the `watch_directories` in your config:

```toml
[monitoring]
watch_directories = [
    "~/Documents",
    "~/Downloads", 
    "~/Projects",
    "~/Desktop"
]
```

### Setting Up AI Providers

#### Local AI (Default)
```toml
[ai]
provider = "local"
local_model_dir = "~/.local/share/clawfs/models"
```

#### OpenAI
```toml
[ai]
provider = "openai"
api_key = "${OPENAI_API_KEY}"  # Use environment variable
model = "gpt-4-turbo"
```

#### Anthropic Claude
```toml
[ai]
provider = "anthropic"
api_key = "${ANTHROPIC_API_KEY}"
model = "claude-3-opus-20240229"
```

#### DeepSeek
```toml
[ai]
provider = "deepseek"
api_key = "${DEEPSEEK_API_KEY}"
model = "deepseek-chat"
```

#### Ollama (Local)
```toml
[ai]
provider = "ollama"
model = "llama2"
base_url = "http://localhost:11434"
```

## Common Tasks

### Organizing Specific File Types

```bash
# Organize only image files
clawfs organize --directories ~/Pictures

# Organize code projects
clawfs organize --directories ~/Projects
```

### Managing Backups

```bash
# Organize without creating backups
clawfs organize --no-backup

# Restore from backup (manual process)
# Backups are stored in ~/.local/share/clawfs/backups
```

### Checking Status

```bash
# Basic status
clawfs status

# Detailed status
clawfs status --detailed

# Status in JSON format
clawfs status --json
```

### Managing Rules

```bash
# List all organization rules
clawfs rules list

# Create a new rule
clawfs rules create

# Export rules to file
clawfs rules export > my_rules.json
```

## Troubleshooting

### Common Issues

#### "Command not found: clawfs"
- Make sure Rust is installed: `rustc --version`
- Reinstall: `cargo install --force --path crates/clawfs-cli`

#### "Permission denied"
- Check file permissions
- Run with appropriate privileges
- Ensure directories exist and are writable

#### "Configuration file not found"
- Run `clawfs init` first
- Check config path: `clawfs config path`

#### "AI provider not available"
- Check API keys for cloud providers
- Ensure local models are downloaded
- Verify network connectivity

### Getting Help

```bash
# View help
clawfs --help

# Command-specific help
clawfs organize --help
clawfs watch --help

# Enable verbose logging
clawfs --verbose organize
```

### Logs

Logs are stored in:
- Console output (when running interactively)
- Log file (if configured in `log_file`)
- System logs (when running as daemon)

## Next Steps

1. **Explore Advanced Features**: Check out the [User Guide](user-guide.md)
2. **Customize Rules**: Create your own organization rules
3. **Install Plugins**: Extend functionality with plugins
4. **Join Community**: Get help and share feedback

## Need Help?

- Check the [FAQ](faq.md)
- Search [GitHub Issues](https://github.com/clawfs-org/clawfs/issues)
- Join our [Discord community](https://discord.gg/clawfs)