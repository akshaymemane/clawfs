# ClawFS - AI-Powered File Organizer

<div align="center">

![ClawFS Logo](docs/images/logo.png)

**An intelligent file organizer for developers with privacy-first architecture**

[![License](https://img.shields.io/badge/license-Apache%202.0%20%7C%20MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)
[![Build Status](https://github.com/clawfs-org/clawfs/actions/workflows/ci.yml/badge.svg)](https://github.com/clawfs-org/clawfs/actions)
[![Documentation](https://img.shields.io/badge/docs-latest-brightgreen.svg)](https://clawfs.org/docs)

</div>

## 🚀 What is ClawFS?

ClawFS is an AI-powered file organizer designed specifically for developers. It helps you automatically organize your files based on content, type, and context using local AI processing with optional cloud API fallbacks.

### ✨ Key Features

- **🤖 AI-Powered Organization**: Uses local ONNX models with optional cloud API support (OpenAI, Anthropic, DeepSeek, Ollama)
- **🔒 Privacy-First**: All processing happens locally by default
- **⚡ Fast & Efficient**: Built in Rust for maximum performance
- **🎯 Developer-Focused**: Understands code projects, dependencies, and development workflows
- **🔄 Real-time Monitoring**: Watches directories and organizes files as they change
- **📚 Learning System**: Adapts to your preferences over time
- **🔌 Extensible Plugin System**: Add custom file handlers and organization rules
- **🖥️ Multiple Interfaces**: CLI, TUI, and desktop app (coming soon)

## 📦 Installation

### Prerequisites

- **Rust 1.70+**: Install from [rustup.rs](https://rustup.rs/)
- **ONNX Runtime**: For local AI processing (optional)

### Quick Install

```bash
# Install from source
cargo install --git https://github.com/clawfs-org/clawfs

# Or using cargo-binstall
cargo binstall clawfs
```

### Platform-Specific Packages

**Linux (Debian/Ubuntu):**
```bash
# Download .deb package
wget https://github.com/clawfs-org/clawfs/releases/latest/download/clawfs_amd64.deb
sudo dpkg -i clawfs_amd64.deb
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

## 🚀 Quick Start

1. **Initialize ClawFS:**
   ```bash
   clawfs init
   ```

2. **Start monitoring your files:**
   ```bash
   clawfs watch
   ```

3. **Organize existing files:**
   ```bash
   clawfs organize
   ```

4. **Check status:**
   ```bash
   clawfs status
   ```

## 🛠️ Configuration

ClawFS uses a TOML configuration file located at `~/.config/clawfs/config.toml`.

### Basic Configuration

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
mode = "suggest"  # move, copy, symlink, or suggest
ask_for_confirmation = true
create_backups = true
conflict_resolution = "rename"  # skip, overwrite, rename, or ask

[ai]
provider = "local"  # local, openai, anthropic, deepseek, ollama
model = "clawfs-default"
prefer_local = true
max_tokens = 1000
temperature = 0.7

[plugins]
enabled = ["code", "document", "image"]
auto_load = true
sandbox_mode = "restricted"
```

### AI Provider Configuration

#### Local (ONNX Runtime)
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
base_url = "https://api.openai.com/v1"  # Optional custom endpoint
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

#### Ollama
```toml
[ai]
provider = "ollama"
model = "llama2"
base_url = "http://localhost:11434"  # Local Ollama instance
```

## 📖 Usage Examples

### Organize Specific Directories

```bash
# Organize only Downloads folder
clawfs organize --directories ~/Downloads

# Dry run to see what would be organized
clawfs organize --dry-run

# Force organization without confirmation
clawfs organize --force
```

### Advanced Monitoring

```bash
# Run as daemon in background
clawfs watch --daemon

# Watch specific directories
clawfs watch --watch ~/Projects --watch ~/Documents

# Exclude specific patterns
clawfs watch --exclude "*.log" --exclude "temp_*"
```

### File Analysis

```bash
# Analyze files without organizing
clawfs analyze ~/Downloads

# Detailed analysis with AI
clawfs analyze --detailed ~/Projects

# Export analysis as JSON
clawfs analyze --json ~/Documents > analysis.json
```

### Rule Management

```bash
# List all organization rules
clawfs rules list

# Create a new rule
clawfs rules create

# Export rules to file
clawfs rules export > my_rules.json

# Import rules from file
clawfs rules import < my_rules.json
```

## 🔌 Plugins

ClawFS supports plugins for custom file handling:

### Built-in Plugins

- **code-plugin**: Organizes code files by language and project type
- **document-plugin**: Handles PDFs, Word documents, and other documents
- **image-plugin**: Organizes images by date, resolution, and content
- **archive-plugin**: Extracts and organizes archive files
- **git-plugin**: Integrates with Git repositories

### Installing Plugins

```bash
# List available plugins
clawfs plugins list

# Install a plugin (coming soon)
clawfs plugins install code-plugin

# Enable/disable plugins
clawfs plugins enable image-plugin
clawfs plugins disable archive-plugin
```

## 🧠 How It Works

### 1. File Monitoring
ClawFS uses efficient file system watchers to detect changes in your specified directories.

### 2. File Analysis
Each file is analyzed using:
- **MIME type detection**
- **Content extraction** (text, metadata, etc.)
- **AI-powered classification** (local or cloud)
- **Project context detection** (Git, package.json, Cargo.toml, etc.)

### 3. Organization Rules
Files are organized based on:
- **File type and category**
- **Content analysis**
- **User preferences and history**
- **Custom organization rules**

### 4. Safe Operations
All file operations are performed safely:
- **Backup creation** before any changes
- **Dry-run mode** to preview changes
- **Undo functionality** for recent operations
- **Conflict resolution** for duplicate files

## 🏗️ Architecture

ClawFS is built as a modular Rust workspace:

```
clawfs/
├── crates/
│   ├── clawfs-core/       # Core library (config, errors, models)
│   ├── clawfs-cli/        # Command-line interface
│   ├── clawfs-tui/        # Terminal user interface
│   ├── clawfs-daemon/     # Background service
│   ├── clawfs-analyzer/   # File analysis engine
│   ├── clawfs-organizer/  # Organization engine
│   ├── clawfs-models/     # ML models and training
│   ├── clawfs-storage/    # Storage layer (SQLite)
│   └── clawfs-plugin/     # Plugin system
├── plugins/               # Built-in plugins
├── docs/                  # Documentation
└── examples/              # Example configurations
```

## 🤝 Contributing

We welcome contributions! Here's how to get started:

1. **Fork the repository**
2. **Create a feature branch:** `git checkout -b feature/amazing-feature`
3. **Make your changes**
4. **Run tests:** `cargo test`
5. **Commit your changes:** `git commit -m 'Add amazing feature'`
6. **Push to the branch:** `git push origin feature/amazing-feature`
7. **Open a Pull Request**

### Development Setup

```bash
# Clone the repository
git clone https://github.com/clawfs-org/clawfs
cd clawfs

# Install dependencies
cargo build

# Run tests
cargo test

# Run linter
cargo clippy --all-targets --all-features

# Format code
cargo fmt

# Build release
cargo build --release
```

### Code Style

- Follow Rust conventions and use `cargo fmt`
- Write comprehensive tests for new features
- Document public APIs with Rustdoc comments
- Use meaningful commit messages

## 📄 License

ClawFS is dual-licensed under:

- **Apache License 2.0** ([LICENSE-APACHE](LICENSE-APACHE))
- **MIT License** ([LICENSE-MIT](LICENSE-MIT))

You may choose either license at your option.

## 🙏 Acknowledgments

- **ONNX Runtime** for local AI inference
- **The Rust community** for excellent libraries and tools
- **All contributors** who help make ClawFS better

## 📞 Support

- **Documentation:** [https://clawfs.org/docs](https://clawfs.org/docs)
- **GitHub Issues:** [https://github.com/clawfs-org/clawfs/issues](https://github.com/clawfs-org/clawfs/issues)
- **Discord:** [Join our community](https://discord.gg/clawfs)

## 📊 Roadmap

See our [Development Roadmap](docs/planning/DEVELOPMENT_ROADMAP.md) for planned features and timeline.

---

<div align="center">

Made with ❤️ by the ClawFS team

[![Star History Chart](https://api.star-history.com/svg?repos=clawfs-org/clawfs&type=Date)](https://star-history.com/#clawfs-org/clawfs&Date)

</div>