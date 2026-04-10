#!/bin/bash

# ClawFS Project Structure Verification
# This script verifies that the project structure is correct

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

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

check_file() {
    local file="$1"
    local description="$2"
    
    if [[ -f "$file" ]]; then
        print_info "✓ $description: $file"
        return 0
    else
        print_error "✗ $description: $file (NOT FOUND)"
        return 1
    fi
}

check_directory() {
    local dir="$1"
    local description="$2"
    
    if [[ -d "$dir" ]]; then
        print_info "✓ $description: $dir"
        return 0
    else
        print_error "✗ $description: $dir (NOT FOUND)"
        return 1
    fi
}

check_crate() {
    local crate="$1"
    local description="$2"
    
    if [[ -d "crates/$crate" ]] && [[ -f "crates/$crate/Cargo.toml" ]]; then
        # Check if it's a library or binary crate
        if [[ "$crate" == "clawfs-cli" ]]; then
            # CLI is a binary crate, should have main.rs
            if [[ -f "crates/$crate/src/main.rs" ]]; then
                print_info "✓ $description: crates/$crate (binary)"
                return 0
            else
                print_error "✗ $description: crates/$crate (missing main.rs)"
                return 1
            fi
        else
            # Other crates are libraries, should have lib.rs
            if [[ -f "crates/$crate/src/lib.rs" ]]; then
                print_info "✓ $description: crates/$crate (library)"
                return 0
            else
                print_error "✗ $description: crates/$crate (missing lib.rs)"
                return 1
            fi
        fi
    else
        print_error "✗ $description: crates/$crate (INCOMPLETE)"
        return 1
    fi
}

verify_project_structure() {
    print_info "Verifying ClawFS project structure..."
    
    local errors=0
    
    # Check root files
    print_info "\n=== Root Files ==="
    check_file "Cargo.toml" "Workspace configuration" || ((errors++))
    check_file "README.md" "README documentation" || ((errors++))
    check_file "LICENSE" "License file" || ((errors++))
    check_file ".gitignore" "Git ignore file" || ((errors++))
    
    # Check documentation
    print_info "\n=== Documentation ==="
    check_directory "docs" "Documentation directory" || ((errors++))
    check_file "docs/getting-started.md" "Getting started guide" || ((errors++))
    check_directory "docs/planning" "Planning documents" || ((errors++))
    check_directory "examples" "Example configurations" || ((errors++))
    check_file "examples/basic-config.toml" "Basic configuration example" || ((errors++))
    check_file "examples/developer-config.toml" "Developer configuration example" || ((errors++))
    
    # Check GitHub workflows
    print_info "\n=== GitHub Workflows ==="
    check_directory ".github/workflows" "GitHub workflows" || ((errors++))
    check_file ".github/workflows/ci.yml" "CI workflow" || ((errors++))
    check_file ".github/workflows/release.yml" "Release workflow" || ((errors++))
    check_file ".github/workflows/security.yml" "Security workflow" || ((errors++))
    check_directory ".github/ISSUE_TEMPLATE" "Issue templates" || ((errors++))
    check_file ".github/ISSUE_TEMPLATE/bug_report.md" "Bug report template" || ((errors++))
    check_file ".github/ISSUE_TEMPLATE/feature_request.md" "Feature request template" || ((errors++))
    check_file ".github/PULL_REQUEST_TEMPLATE.md" "PR template" || ((errors++))
    check_file ".github/dependabot.yml" "Dependabot configuration" || ((errors++))
    
    # Check scripts
    print_info "\n=== Scripts ==="
    check_directory "scripts" "Scripts directory" || ((errors++))
    check_file "scripts/build-release.sh" "Release build script" || ((errors++))
    check_file "scripts/run-tests.sh" "Test runner script" || ((errors++))
    check_file "scripts/benchmark.sh" "Benchmark script" || ((errors++))
    check_file "scripts/setup-dev.sh" "Development setup script" || ((errors++))
    
    # Check crates
    print_info "\n=== Rust Crates ==="
    check_crate "clawfs-core" "Core library" || ((errors++))
    check_crate "clawfs-cli" "CLI application" || ((errors++))
    check_crate "clawfs-tui" "Terminal UI" || ((errors++))
    check_crate "clawfs-daemon" "Background service" || ((errors++))
    check_crate "clawfs-analyzer" "File analysis engine" || ((errors++))
    check_crate "clawfs-organizer" "Organization engine" || ((errors++))
    check_crate "clawfs-models" "ML models" || ((errors++))
    check_crate "clawfs-storage" "Storage layer" || ((errors++))
    check_crate "clawfs-plugin" "Plugin system" || ((errors++))
    
    # Check crate source files
    print_info "\n=== Crate Source Files ==="
    check_file "crates/clawfs-core/src/config.rs" "Core configuration module" || ((errors++))
    check_file "crates/clawfs-core/src/error.rs" "Core error module" || ((errors++))
    check_file "crates/clawfs-core/src/fs.rs" "Core filesystem module" || ((errors++))
    check_file "crates/clawfs-core/src/model.rs" "Core model module" || ((errors++))
    check_file "crates/clawfs-core/src/util.rs" "Core utility module" || ((errors++))
    check_file "crates/clawfs-cli/src/main.rs" "CLI main entry point" || ((errors++))
    check_file "crates/clawfs-cli/src/opts.rs" "CLI options" || ((errors++))
    check_file "crates/clawfs-cli/src/commands.rs" "CLI commands" || ((errors++))
    
    # Check other directories
    print_info "\n=== Other Directories ==="
    check_directory "plugins" "Plugins directory" || ((errors++))
    check_directory "tests" "Tests directory" || ((errors++))
    
    return $errors
}

verify_cargo_toml() {
    print_info "\n=== Cargo.toml Verification ==="
    
    local errors=0
    
    # Check workspace Cargo.toml
    if grep -q "\[workspace\]" Cargo.toml; then
        print_info "✓ Workspace configuration found"
    else
        print_error "✗ Workspace configuration missing"
        ((errors++))
    fi
    
    # Check member crates
    local expected_members=9
    local actual_members=$(grep -c "clawfs-" Cargo.toml)
    
    if [[ $actual_members -ge $expected_members ]]; then
        print_info "✓ Found $actual_members crate members (expected: $expected_members)"
    else
        print_error "✗ Found only $actual_members crate members (expected: $expected_members)"
        ((errors++))
    fi
    
    # Check crate Cargo.toml files
    for crate in crates/*/Cargo.toml; do
        if [[ -f "$crate" ]]; then
            local crate_name=$(basename $(dirname "$crate"))
            if grep -q "name = \"$crate_name\"" "$crate"; then
                print_info "✓ $crate_name: Cargo.toml looks good"
            else
                print_error "✗ $crate_name: Cargo.toml name mismatch"
                ((errors++))
            fi
        fi
    done
    
    return $errors
}

verify_dependencies() {
    print_info "\n=== Dependency Verification ==="
    
    local errors=0
    
    # Check for critical dependencies in workspace
    local critical_deps=("anyhow" "thiserror" "serde" "tokio" "tracing")
    
    for dep in "${critical_deps[@]}"; do
        if grep -q "$dep" Cargo.toml; then
            print_info "✓ Workspace dependency: $dep"
        else
            print_error "✗ Missing workspace dependency: $dep"
            ((errors++))
        fi
    done
    
    # Check core crate dependencies
    if grep -q "notify" crates/clawfs-core/Cargo.toml; then
        print_info "✓ Core crate has file system monitoring (notify)"
    else
        print_error "✗ Core crate missing file system monitoring"
        ((errors++))
    fi
    
    if grep -q "clap" crates/clawfs-cli/Cargo.toml; then
        print_info "✓ CLI crate has argument parsing (clap)"
    else
        print_error "✗ CLI crate missing argument parsing"
        ((errors++))
    fi
    
    return $errors
}

verify_configuration() {
    print_info "\n=== Configuration Verification ==="
    
    local errors=0
    
    # Check example configurations
    if [[ -f "examples/basic-config.toml" ]]; then
        if grep -q "\[general\]" examples/basic-config.toml && \
           grep -q "\[monitoring\]" examples/basic-config.toml && \
           grep -q "\[organization\]" examples/basic-config.toml && \
           grep -q "\[ai\]" examples/basic-config.toml; then
            print_info "✓ Basic configuration has all sections"
        else
            print_error "✗ Basic configuration missing sections"
            ((errors++))
        fi
    fi
    
    # Check AI provider configurations
    local ai_providers=("local" "openai" "anthropic" "deepseek" "ollama")
    for provider in "${ai_providers[@]}"; do
        if grep -qi "provider.*=.*\"$provider\"" examples/*.toml 2>/dev/null; then
            print_info "✓ AI provider configured: $provider"
        else
            print_warn "⚠ AI provider not in examples: $provider"
        fi
    done
    
    return $errors
}

main() {
    print_info "Starting ClawFS project verification..."
    
    local total_errors=0
    local stage_errors=0
    
    # Verify project structure
    stage_errors=0
    verify_project_structure
    stage_errors=$?
    total_errors=$((total_errors + stage_errors))
    
    # Verify Cargo.toml
    stage_errors=0
    verify_cargo_toml
    stage_errors=$?
    total_errors=$((total_errors + stage_errors))
    
    # Verify dependencies
    stage_errors=0
    verify_dependencies
    stage_errors=$?
    total_errors=$((total_errors + stage_errors))
    
    # Verify configuration
    stage_errors=0
    verify_configuration
    stage_errors=$?
    total_errors=$((total_errors + stage_errors))
    
    # Summary
    print_info "\n=== Verification Summary ==="
    
    if [[ $total_errors -eq 0 ]]; then
        print_info "✅ All checks passed! Project structure is correct."
        print_info "\nNext steps:"
        print_info "1. Install Rust: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
        print_info "2. Setup development: ./scripts/setup-dev.sh"
        print_info "3. Build project: cargo build"
        print_info "4. Run tests: ./scripts/run-tests.sh"
    else
        print_error "❌ Found $total_errors issue(s) that need to be fixed."
        print_info "\nCommon issues to check:"
        print_info "- Missing files or directories"
        print_info "- Incorrect Cargo.toml configurations"
        print_info "- Missing dependencies"
        exit 1
    fi
}

# Run main function
main "$@"