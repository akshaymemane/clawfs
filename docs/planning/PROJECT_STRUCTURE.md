# ClawFS Project Structure

This document outlines the actual file structure for the ClawFS implementation.

## Repository Structure
```
clawfs/
├── Cargo.toml                    # Workspace configuration
├── Cargo.lock
├── README.md
├── LICENSE-APACHE
├── LICENSE-MIT                   # Dual licensing option
├── CODE_OF_CONDUCT.md
├── CONTRIBUTING.md
├── CHANGELOG.md
├── SECURITY.md
├── .gitignore
├── .github/                      # GitHub configuration
│   ├── workflows/
│   │   ├── ci.yml               # Continuous integration
│   │   ├── release.yml          # Release automation
│   │   └── security.yml         # Security scanning
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug_report.md
│   │   ├── feature_request.md
│   │   └── config.yml
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── dependabot.yml
├── .vscode/                      # VS Code configuration
│   ├── settings.json
│   ├── extensions.json
│   └── launch.json
├── docs/                         # Documentation
│   ├── index.md
│   ├── getting-started.md
│   ├── user-guide.md
│   ├── api-reference.md
│   ├── architecture.md
│   ├── plugins.md
│   ├── contributing.md
│   └── images/
├── examples/                     # Example configurations
│   ├── basic-config.toml
│   ├── developer-config.toml
│   ├── data-scientist-config.toml
│   └── team-config.toml
├── crates/                       # Rust workspace crates
│   ├── clawfs-core/             # Core library
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── config.rs
│   │   │   ├── error.rs
│   │   │   ├── fs/
│   │   │   ├── model/
│   │   │   └── util.rs
│   │   └── tests/
│   ├── clawfs-cli/              # CLI application
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── commands/
│   │   │   └── opts.rs
│   │   └── tests/
│   ├── clawfs-tui/              # Terminal UI
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── ui/
│   │   │   └── components/
│   │   └── tests/
│   ├── clawfs-daemon/           # Background service
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── service.rs
│   │   │   └── ipc.rs
│   │   └── tests/
│   ├── clawfs-analyzer/         # File analysis engine
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── detector.rs
│   │   │   ├── extractor.rs
│   │   │   ├── classifier.rs
│   │   │   └── project.rs
│   │   └── tests/
│   ├── clawfs-organizer/        # Organization engine
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── rules.rs
│   │   │   ├── operations.rs
│   │   │   ├── learning.rs
│   │   │   └── conflict.rs
│   │   └── tests/
│   ├── clawfs-models/           # ML models
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── classifier.rs
│   │   │   ├── embeddings.rs
│   │   │   └── training.rs
│   │   ├── models/              # Trained model files
│   │   └── tests/
│   ├── clawfs-storage/          # Storage layer
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── database.rs
│   │   │   ├── index.rs
│   │   │   └── cache.rs
│   │   └── tests/
│   └── clawfs-plugin/           # Plugin system
│       ├── Cargo.toml
│       ├── src/
│       │   ├── lib.rs
│       │   ├── api.rs
│       │   ├── manager.rs
│       │   └── sandbox.rs
│       └── tests/
├── plugins/                      # Built-in plugins
│   ├── code-plugin/             # Code file plugin
│   ├── document-plugin/         # Document plugin
│   ├── image-plugin/            # Image plugin
│   ├── archive-plugin/          # Archive plugin
│   └── git-plugin/              # Git integration plugin
├── tests/                       # Integration tests
│   ├── integration/
│   ├── performance/
│   └── fixtures/                # Test files and data
├── scripts/                     # Development scripts
│   ├── build-release.sh
│   ├── run-tests.sh
│   ├── benchmark.sh
│   ├── train-models.sh
│   └── generate-docs.sh
├── fuzz/                        # Fuzzing tests
│   ├── Cargo.toml
│   └── fuzz_targets/
├── benches/                     # Benchmark suites
│   ├── Cargo.toml
│   └── src/
├── models/                      # ML model training code
│   ├── train_classifier.py
│   ├── requirements.txt
│   └── data/                    # Training data
└── design/                      # Design documents
    ├── architecture-diagrams/
    ├── ui-mockups/
    └── decisions/               # Architecture Decision Records
```

## Crate Dependencies

### Core Dependencies
```toml
# clawfs-core/Cargo.toml
[dependencies]
anyhow = "1.0"           # Error handling
thiserror = "1.0"        # Custom error types
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"             # Configuration
chrono = "0.4"           # Date/time handling
log = "0.4"              # Logging
tracing = "0.1"          # Structured logging
async-trait = "0.1"      # Async trait support
tokio = { version = "1.0", features = ["full"] }
```

### File System Dependencies
```toml
notify = "6.0"           # File system events
walkdir = "2.0"          # Directory walking
filetime = "0.2"         # File time operations
same-file = "1.0"        # File comparison
```

### Analysis Dependencies
```toml
infer = "0.13"           # MIME type detection
pdf-extract = "0.7"      # PDF content extraction
image = "0.24"           # Image metadata
zip = "0.6"              # Archive handling
```

### AI/ML Dependencies
```toml
onnxruntime = "0.1"      # ONNX Runtime binding
ndarray = "0.15"         # Numerical arrays
tokenizers = "0.13"      # Text tokenization
```

### UI Dependencies
```toml
# CLI
clap = { version = "4.0", features = ["derive"] }
indicatif = "0.17"       # Progress bars
console = "0.15"         # Terminal utilities

# TUI
ratatui = "0.24"         # Terminal UI
crossterm = "0.27"       # Cross-platform terminal

# Desktop
tauri = "2.0"            # Desktop application framework
```

## Build Configuration

### Workspace Cargo.toml
```toml
[workspace]
members = [
    "crates/clawfs-core",
    "crates/clawfs-cli",
    "crates/clawfs-tui",
    "crates/clawfs-daemon",
    "crates/clawfs-analyzer",
    "crates/clawfs-organizer",
    "crates/clawfs-models",
    "crates/clawfs-storage",
    "crates/clawfs-plugin",
]

resolver = "2"

[workspace.dependencies]
# Shared dependencies across crates
anyhow = "1.0"
thiserror = "1.0"
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1.0", features = ["full"] }
tracing = "0.1"
```

### Release Profile
```toml
[profile.release]
codegen-units = 1
lto = true
opt-level = 3
strip = true
```

## Development Environment Setup

### Prerequisites
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Rust components
rustup component add rustfmt clippy

# Install build dependencies (Ubuntu/Debian)
sudo apt install build-essential pkg-config libssl-dev

# Install ONNX Runtime (Linux)
wget https://github.com/microsoft/onnxruntime/releases/download/v1.15.1/onnxruntime-linux-x64-1.15.1.tgz
tar -xzf onnxruntime-linux-x64-1.15.1.tgz
sudo cp onnxruntime-linux-x64-1.15.1/lib/* /usr/local/lib/
sudo ldconfig
```

### Development Commands
```bash
# Build all crates
cargo build

# Run tests
cargo test

# Run clippy (linting)
cargo clippy --all-targets --all-features

# Format code
cargo fmt

# Build release
cargo build --release

# Run benchmarks
cargo bench

# Generate documentation
cargo doc --open
```

## Package Distribution

### Linux Packages
```bash
# Debian/Ubuntu (.deb)
cargo deb

# RedHat/Fedora (.rpm)
cargo rpm

# Arch Linux (PKGBUILD)
# See packaging/arch/PKGBUILD
```

### macOS Packages
```bash
# Homebrew formula
# See packaging/homebrew/clawfs.rb

# DMG installer
# See packaging/macos/create-dmg.sh
```

### Windows Packages
```bash
# MSI installer
# See packaging/windows/create-msi.ps1

# Chocolatey package
# See packaging/chocolatey/clawfs.nuspec
```

## Continuous Integration

### GitHub Actions Workflow
```yaml
name: CI

on:
  push:
    branches: [ main ]
  pull_request:
    branches: [ main ]

jobs:
  test:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
        rust: [stable, beta]

    steps:
    - uses: actions/checkout@v3
    
    - name: Install Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: ${{ matrix.rust }}
        override: true
        components: rustfmt, clippy
    
    - name: Cache dependencies
      uses: actions/cache@v3
      with:
        path: |
          ~/.cargo/registry
          ~/.cargo/git
          target
        key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
    
    - name: Check formatting
      run: cargo fmt -- --check
    
    - name: Clippy
      run: cargo clippy --all-targets --all-features -- -D warnings
    
    - name: Run tests
      run: cargo test --all-features
    
    - name: Build release
      run: cargo build --release
```

## Code Organization Principles

### Module Structure
1. **Flat is better than nested:** Keep module hierarchy shallow
2. **Single responsibility:** Each module should have one clear purpose
3. **Feature-based organization:** Group related functionality together
4. **Public API design:** Carefully design what's exposed from each crate

### Error Handling
1. **Use thiserror for library errors:** Define clear error types
2. **Use anyhow for application errors:** Convenient error handling in binaries
3. **Contextual errors:** Include relevant context in error messages
4. **Error conversion:** Convert between error types at boundaries

### Testing Strategy
1. **Unit tests:** Test individual functions and modules
2. **Integration tests:** Test crate boundaries and interactions
3. **Property tests:** Use proptest for generative testing
4. **Fuzz testing:** Use cargo fuzz for security testing
5. **Benchmark tests:** Use criterion for performance testing

### Documentation
1. **Rustdoc comments:** Document all public API items
2. **Examples:** Include runnable examples in documentation
3. **Architecture decisions:** Record decisions in ADRs
4. **User guides:** Comprehensive documentation for end users
5. **Contributor guides:** Clear instructions for developers

This structure provides a solid foundation for implementing ClawFS while maintaining code quality, performance, and developer experience.