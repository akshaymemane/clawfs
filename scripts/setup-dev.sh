#!/bin/bash

# ClawFS Development Setup Script
# This script sets up a development environment for ClawFS

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
RUST_VERSION="stable"
TOOLS=("rustfmt" "clippy" "cargo-audit" "cargo-tarpaulin" "cargo-llvm-cov")

# Functions
print_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

show_help() {
    cat << EOF
ClawFS Development Setup Script

Usage: $0 [OPTIONS]

Options:
  -h, --help          Show this help message
  -v, --version VER   Rust version to install (default: stable)
  --no-tools          Skip installing development tools
  --minimal           Minimal setup (only Rust)
  --full              Full setup (Rust + all tools + dependencies)

Examples:
  $0                    # Standard setup
  $0 --minimal          # Install only Rust
  $0 --full             # Install everything
EOF
}

parse_args() {
    while [[ $# -gt 0 ]]; do
        case $1 in
            -h|--help)
                show_help
                exit 0
                ;;
            -v|--version)
                if [[ -n "${2:-}" ]]; then
                    RUST_VERSION="$2"
                    shift 2
                else
                    print_error "Missing argument for --version"
                    exit 1
                fi
                ;;
            --no-tools)
                TOOLS=()
                shift
                ;;
            --minimal)
                TOOLS=()
                shift
                ;;
            --full)
                # Keep all tools
                shift
                ;;
            *)
                print_error "Unknown option: $1"
                show_help
                exit 1
                ;;
        esac
    done
}

check_os() {
    print_info "Detecting operating system..."
    
    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        OS="linux"
        print_info "Detected: Linux"
    elif [[ "$OSTYPE" == "darwin"* ]]; then
        OS="macos"
        print_info "Detected: macOS"
    elif [[ "$OSTYPE" == "cygwin" ]] || [[ "$OSTYPE" == "msys" ]] || [[ "$OSTYPE" == "win32" ]]; then
        OS="windows"
        print_info "Detected: Windows"
    else
        OS="unknown"
        print_warn "Unknown operating system: $OSTYPE"
    fi
}

install_rust() {
    print_info "Installing Rust..."
    
    if command -v rustc &> /dev/null; then
        print_info "Rust is already installed: $(rustc --version)"
        return 0
    fi
    
    print_info "Installing Rust via rustup..."
    
    # Download and run rustup
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain "$RUST_VERSION"
    
    # Source cargo path
    if [[ -f "$HOME/.cargo/env" ]]; then
        source "$HOME/.cargo/env"
    fi
    
    # Verify installation
    if command -v rustc &> /dev/null; then
        print_info "Rust installed successfully: $(rustc --version)"
    else
        print_error "Rust installation failed"
        exit 1
    fi
}

install_system_deps() {
    print_info "Installing system dependencies..."
    
    case "$OS" in
        linux)
            install_linux_deps
            ;;
        macos)
            install_macos_deps
            ;;
        windows)
            install_windows_deps
            ;;
        *)
            print_warn "Skipping system dependencies for unknown OS"
            ;;
    esac
}

install_linux_deps() {
    print_info "Installing Linux dependencies..."
    
    # Detect package manager
    if command -v apt-get &> /dev/null; then
        # Debian/Ubuntu
        print_info "Using apt (Debian/Ubuntu)"
        sudo apt-get update
        sudo apt-get install -y \
            build-essential \
            pkg-config \
            libssl-dev \
            libsqlite3-dev \
            libonnxruntime-dev \
            curl \
            git
    elif command -v dnf &> /dev/null; then
        # Fedora/RHEL
        print_info "Using dnf (Fedora/RHEL)"
        sudo dnf install -y \
            gcc \
            gcc-c++ \
            pkgconfig \
            openssl-devel \
            sqlite-devel \
            onnxruntime-devel \
            curl \
            git
    elif command -v pacman &> /dev/null; then
        # Arch Linux
        print_info "Using pacman (Arch Linux)"
        sudo pacman -Syu --noconfirm \
            base-devel \
            pkg-config \
            openssl \
            sqlite \
            onnxruntime \
            curl \
            git
    else
        print_warn "Unknown package manager. Please install dependencies manually."
    fi
}

install_macos_deps() {
    print_info "Installing macOS dependencies..."
    
    # Check for Homebrew
    if ! command -v brew &> /dev/null; then
        print_info "Installing Homebrew..."
        /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
    fi
    
    # Install dependencies
    brew install \
        pkg-config \
        openssl \
        sqlite \
        onnxruntime \
        curl \
        git
}

install_windows_deps() {
    print_info "Installing Windows dependencies..."
    
    # Check for Chocolatey
    if ! command -v choco &> /dev/null; then
        print_info "Installing Chocolatey..."
        powershell -Command "Set-ExecutionPolicy Bypass -Scope Process -Force; [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))"
    fi
    
    # Install dependencies
    choco install -y \
        visualstudio2022buildtools \
        llvm \
        sqlite \
        curl \
        git
}

install_dev_tools() {
    if [[ ${#TOOLS[@]} -eq 0 ]]; then
        print_info "Skipping development tools installation"
        return 0
    fi
    
    print_info "Installing development tools..."
    
    for tool in "${TOOLS[@]}"; do
        print_info "Installing $tool..."
        
        case "$tool" in
            rustfmt|clippy)
                rustup component add "$tool"
                ;;
            cargo-*)
                cargo install "$tool"
                ;;
            *)
                print_warn "Unknown tool: $tool"
                ;;
        esac
    done
    
    print_info "Development tools installed."
}

setup_project() {
    print_info "Setting up project..."
    
    # Create necessary directories
    mkdir -p \
        docs/images \
        examples \
        tests/integration \
        tests/performance \
        tests/fixtures \
        plugins \
        scripts
    
    # Initialize git if not already
    if [[ ! -d .git ]]; then
        print_info "Initializing git repository..."
        git init
        git add .
        git commit -m "Initial commit: ClawFS project structure"
    fi
    
    # Create .env file template
    if [[ ! -f .env.example ]]; then
        cat > .env.example << EOF
# ClawFS Environment Variables
# Copy to .env and fill in your values

# OpenAI API Key
# OPENAI_API_KEY=sk-...

# Anthropic API Key
# ANTHROPIC_API_KEY=sk-ant-...

# DeepSeek API Key
# DEEPSEEK_API_KEY=...

# Hugging Face Token
# HUGGINGFACE_TOKEN=hf_...

# Custom API Base URL
# CLAWFS_API_BASE_URL=http://localhost:8080
EOF
        print_info "Created .env.example file"
    fi
    
    print_info "Project setup complete."
}

verify_setup() {
    print_info "Verifying setup..."
    
    local errors=0
    
    # Check Rust
    if ! command -v rustc &> /dev/null; then
        print_error "Rust not found"
        ((errors++))
    else
        print_info "✓ Rust: $(rustc --version)"
    fi
    
    # Check Cargo
    if ! command -v cargo &> /dev/null; then
        print_error "Cargo not found"
        ((errors++))
    else
        print_info "✓ Cargo: $(cargo --version | cut -d' ' -f2)"
    fi
    
    # Check Git
    if ! command -v git &> /dev/null; then
        print_warn "Git not found (optional)"
    else
        print_info "✓ Git: $(git --version | cut -d' ' -f3)"
    fi
    
    # Check project structure
    local required_dirs=("crates" "docs" "examples")
    for dir in "${required_dirs[@]}"; do
        if [[ ! -d "$dir" ]]; then
            print_warn "Directory not found: $dir"
        else
            print_info "✓ Directory: $dir"
        fi
    done
    
    if [[ $errors -eq 0 ]]; then
        print_info "✓ Setup verification passed!"
    else
        print_error "Setup verification failed with $errors error(s)"
        return 1
    fi
}

show_next_steps() {
    cat << EOF

=== Development Environment Ready! ===

Next steps:

1. Build the project:
   cargo build

2. Run tests:
   cargo test

3. Check code formatting:
   cargo fmt -- --check

4. Run linter:
   cargo clippy --all-targets --all-features

5. Build and run CLI:
   cargo run --bin clawfs -- --help

6. Generate documentation:
   cargo doc --open

Useful commands:
- ./scripts/run-tests.sh    # Run all tests
- ./scripts/build-release.sh # Build release binaries
- ./scripts/benchmark.sh     # Run benchmarks

Documentation:
- Getting started: docs/getting-started.md
- Configuration: examples/basic-config.toml
- Development: CONTRIBUTING.md

Happy coding! 🦀
EOF
}

main() {
    # Parse command line arguments
    parse_args "$@"
    
    # Check OS
    check_os
    
    # Install Rust
    install_rust
    
    # Install system dependencies
    install_system_deps
    
    # Install development tools
    install_dev_tools
    
    # Setup project
    setup_project
    
    # Verify setup
    verify_setup
    
    # Show next steps
    show_next_steps
}

# Run main function
main "$@"