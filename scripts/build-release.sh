#!/bin/bash

# ClawFS Release Build Script
# This script builds release binaries for all supported platforms

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
VERSION=$(grep -m1 'version' Cargo.toml | cut -d'"' -f2)
TARGETS=(
    "x86_64-unknown-linux-gnu"
    "aarch64-unknown-linux-gnu"
    "x86_64-apple-darwin"
    "aarch64-apple-darwin"
    "x86_64-pc-windows-msvc"
    "aarch64-pc-windows-msvc"
)
BUILD_DIR="target/release"
DIST_DIR="dist"
PACKAGE_NAME="clawfs"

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

check_dependencies() {
    print_info "Checking dependencies..."
    
    # Check for Rust
    if ! command -v rustc &> /dev/null; then
        print_error "Rust is not installed. Please install Rust from https://rustup.rs/"
        exit 1
    fi
    
    # Check for cargo
    if ! command -v cargo &> /dev/null; then
        print_error "Cargo is not installed. Please install Rust from https://rustup.rs/"
        exit 1
    fi
    
    # Check for cross (for cross-compilation)
    if ! command -v cross &> /dev/null; then
        print_warn "cross is not installed. Installing..."
        cargo install cross
    fi
    
    print_info "Dependencies check passed."
}

setup_build_environment() {
    print_info "Setting up build environment..."
    
    # Create distribution directory
    mkdir -p "$DIST_DIR"
    
    # Add Rust targets
    for target in "${TARGETS[@]}"; do
        print_info "Adding target: $target"
        rustup target add "$target" || true
    done
    
    print_info "Build environment ready."
}

build_for_target() {
    local target=$1
    local binary_name="clawfs"
    
    print_info "Building for $target..."
    
    # Set binary extension for Windows
    if [[ "$target" == *"windows"* ]]; then
        binary_name="clawfs.exe"
    fi
    
    # Build the binary
    if [[ "$target" == *"linux"* ]] || [[ "$target" == *"windows"* ]]; then
        # Use cross for Linux and Windows targets
        cross build --release --target "$target"
    else
        # Use cargo for macOS targets
        cargo build --release --target "$target"
    fi
    
    # Strip debug symbols (where supported)
    local binary_path="target/$target/release/$binary_name"
    if [[ -f "$binary_path" ]]; then
        if command -v strip &> /dev/null && [[ "$target" != *"windows"* ]]; then
            strip "$binary_path" 2>/dev/null || true
        fi
        
        # Create package
        package_binary "$target" "$binary_path" "$binary_name"
    else
        print_error "Binary not found: $binary_path"
        return 1
    fi
}

package_binary() {
    local target=$1
    local binary_path=$2
    local binary_name=$3
    local package_name="${PACKAGE_NAME}-${VERSION}-${target}"
    
    print_info "Packaging $target..."
    
    # Create temporary directory
    local temp_dir=$(mktemp -d)
    
    # Copy binary
    cp "$binary_path" "$temp_dir/$binary_name"
    
    # Create archive based on platform
    if [[ "$target" == *"windows"* ]]; then
        # ZIP for Windows
        cd "$temp_dir"
        zip -r "$package_name.zip" "$binary_name"
        cd - > /dev/null
        mv "$temp_dir/$package_name.zip" "$DIST_DIR/"
    else
        # Tar.gz for Unix-like systems
        tar -czf "$DIST_DIR/$package_name.tar.gz" -C "$temp_dir" "$binary_name"
    fi
    
    # Clean up
    rm -rf "$temp_dir"
    
    print_info "Package created: $DIST_DIR/$package_name.*"
}

build_deb_package() {
    print_info "Building Debian package..."
    
    if ! command -v cargo-deb &> /dev/null; then
        print_warn "cargo-deb not installed. Installing..."
        cargo install cargo-deb
    fi
    
    cargo deb --target x86_64-unknown-linux-gnu
    
    # Copy .deb package to dist directory
    cp target/x86_64-unknown-linux-gnu/debian/*.deb "$DIST_DIR/" 2>/dev/null || true
}

build_rpm_package() {
    print_info "Building RPM package..."
    
    if ! command -v cargo-rpm &> /dev/null; then
        print_warn "cargo-rpm not installed. Skipping RPM build."
        return 0
    fi
    
    cargo rpm build --target x86_64-unknown-linux-gnu
    
    # Copy .rpm package to dist directory
    cp target/x86_64-unknown-linux-gnu/rpmbuild/RPMS/x86_64/*.rpm "$DIST_DIR/" 2>/dev/null || true
}

generate_checksums() {
    print_info "Generating checksums..."
    
    cd "$DIST_DIR"
    shasum -a 256 * > "SHA256SUMS"
    cd - > /dev/null
    
    print_info "Checksums generated: $DIST_DIR/SHA256SUMS"
}

create_release_notes() {
    print_info "Creating release notes..."
    
    cat > "$DIST_DIR/RELEASE_NOTES.md" << EOF
# ClawFS v$VERSION Release Notes

## Downloads

### Binaries
$(for file in "$DIST_DIR"/*.tar.gz "$DIST_DIR"/*.zip; do
    if [[ -f "$file" ]]; then
        filename=$(basename "$file")
        echo "- [$filename]($filename)"
    fi
done)

### Packages
$(for file in "$DIST_DIR"/*.deb "$DIST_DIR"/*.rpm; do
    if [[ -f "$file" ]]; then
        filename=$(basename "$file")
        echo "- [$filename]($filename)"
    fi
done)

## Installation

### From Binary
\`\`\`bash
# Extract the archive
tar -xzf clawfs-$VERSION-\$(uname -m)-\$(uname -s | tr '[:upper:]' '[:lower:]').tar.gz

# Move to PATH
sudo mv clawfs /usr/local/bin/
\`\`\`

### From Package
\`\`\`bash
# Debian/Ubuntu
sudo dpkg -i clawfs_*.deb

# Fedora/RHEL
sudo rpm -i clawfs_*.rpm
\`\`\`

## Verification

Verify the integrity of downloaded files:

\`\`\`bash
# Check SHA256 checksums
sha256sum -c SHA256SUMS
\`\`\`

## Changes

$(git log --oneline --no-decorate $(git describe --tags --abbrev=0 2>/dev/null || echo "HEAD")..HEAD | sed 's/^/- /')

## Support

- Documentation: https://clawfs.org/docs
- Issues: https://github.com/clawfs-org/clawfs/issues
- Discord: https://discord.gg/clawfs
EOF
    
    print_info "Release notes created: $DIST_DIR/RELEASE_NOTES.md"
}

main() {
    print_info "Starting ClawFS v$VERSION release build..."
    
    # Check dependencies
    check_dependencies
    
    # Setup environment
    setup_build_environment
    
    # Build for all targets
    for target in "${TARGETS[@]}"; do
        if build_for_target "$target"; then
            print_info "Successfully built for $target"
        else
            print_warn "Failed to build for $target"
        fi
    done
    
    # Build packages
    build_deb_package
    build_rpm_package
    
    # Generate checksums
    generate_checksums
    
    # Create release notes
    create_release_notes
    
    print_info "Build completed successfully!"
    print_info "Distribution files are in: $DIST_DIR/"
    
    # Show summary
    echo ""
    echo "=== Build Summary ==="
    echo "Version: $VERSION"
    echo "Files built:"
    ls -la "$DIST_DIR/" | grep -v "^total"
}

# Run main function
main "$@"