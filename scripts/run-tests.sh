#!/bin/bash

# ClawFS Test Runner
# This script runs all tests for ClawFS

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
TEST_TYPES=("unit" "integration" "doc" "bench")
CARGO_FLAGS=""
VERBOSE=false
COVERAGE=false
PARALLEL=true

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
ClawFS Test Runner

Usage: $0 [OPTIONS]

Options:
  -h, --help          Show this help message
  -v, --verbose       Enable verbose output
  -c, --coverage      Generate code coverage report
  -s, --sequential    Run tests sequentially (not in parallel)
  -t, --type TYPE     Run specific test type: unit, integration, doc, bench, all
  --features FEATURES Comma-separated list of features to test
  --no-default-features  Disable default features

Examples:
  $0                    # Run all tests
  $0 -v                 # Run all tests with verbose output
  $0 -c                 # Run tests with coverage
  $0 -t unit            # Run only unit tests
  $0 -t integration     # Run only integration tests
EOF
}

parse_args() {
    while [[ $# -gt 0 ]]; do
        case $1 in
            -h|--help)
                show_help
                exit 0
                ;;
            -v|--verbose)
                VERBOSE=true
                CARGO_FLAGS="$CARGO_FLAGS --verbose"
                shift
                ;;
            -c|--coverage)
                COVERAGE=true
                shift
                ;;
            -s|--sequential)
                PARALLEL=false
                CARGO_FLAGS="$CARGO_FLAGS -- --test-threads=1"
                shift
                ;;
            -t|--type)
                if [[ -n "${2:-}" ]]; then
                    TEST_TYPES=("$2")
                    shift 2
                else
                    print_error "Missing argument for --type"
                    exit 1
                fi
                ;;
            --features)
                if [[ -n "${2:-}" ]]; then
                    CARGO_FLAGS="$CARGO_FLAGS --features $2"
                    shift 2
                else
                    print_error "Missing argument for --features"
                    exit 1
                fi
                ;;
            --no-default-features)
                CARGO_FLAGS="$CARGO_FLAGS --no-default-features"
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
    
    # Check for cargo-llvm-cov if coverage is enabled
    if [[ "$COVERAGE" == true ]] && ! command -v cargo-llvm-cov &> /dev/null; then
        print_warn "cargo-llvm-cov not installed. Installing..."
        cargo install cargo-llvm-cov
    fi
    
    print_info "Dependencies check passed."
}

run_unit_tests() {
    print_info "Running unit tests..."
    
    local cmd="cargo test $CARGO_FLAGS --lib"
    
    if [[ "$VERBOSE" == true ]]; then
        cmd="$cmd -- --nocapture"
    fi
    
    eval "$cmd"
    
    print_info "Unit tests completed."
}

run_integration_tests() {
    print_info "Running integration tests..."
    
    # Check if integration tests directory exists
    if [[ ! -d "tests/integration" ]]; then
        print_warn "Integration tests directory not found. Skipping."
        return 0
    fi
    
    local cmd="cargo test $CARGO_FLAGS --test '*'"
    
    if [[ "$VERBOSE" == true ]]; then
        cmd="$cmd -- --nocapture"
    fi
    
    eval "$cmd"
    
    print_info "Integration tests completed."
}

run_doc_tests() {
    print_info "Running documentation tests..."
    
    local cmd="cargo test $CARGO_FLAGS --doc"
    
    if [[ "$VERBOSE" == true ]]; then
        cmd="$cmd -- --nocapture"
    fi
    
    eval "$cmd"
    
    print_info "Documentation tests completed."
}

run_benchmarks() {
    print_info "Running benchmarks..."
    
    # Check if criterion is available
    if ! grep -q "criterion" Cargo.toml; then
        print_warn "Criterion not found in dependencies. Skipping benchmarks."
        return 0
    fi
    
    local cmd="cargo bench $CARGO_FLAGS"
    
    if [[ "$VERBOSE" == true ]]; then
        cmd="$cmd -- --nocapture"
    fi
    
    eval "$cmd"
    
    print_info "Benchmarks completed."
}

run_coverage() {
    print_info "Running tests with coverage..."
    
    if ! command -v cargo-llvm-cov &> /dev/null; then
        print_error "cargo-llvm-cov is not installed. Install with: cargo install cargo-llvm-cov"
        exit 1
    fi
    
    local cmd="cargo llvm-cov $CARGO_FLAGS --all-features --workspace --lcov --output-path lcov.info"
    
    eval "$cmd"
    
    print_info "Coverage report generated: lcov.info"
    
    # Generate HTML report if lcov is available
    if command -v genhtml &> /dev/null; then
        genhtml lcov.info --output-directory coverage-html
        print_info "HTML coverage report: coverage-html/index.html"
    fi
}

run_clippy() {
    print_info "Running Clippy..."
    
    local cmd="cargo clippy $CARGO_FLAGS --all-targets --all-features -- -D warnings"
    
    eval "$cmd"
    
    print_info "Clippy completed."
}

run_fmt_check() {
    print_info "Checking code formatting..."
    
    local cmd="cargo fmt -- --check"
    
    eval "$cmd"
    
    print_info "Formatting check completed."
}

run_all_tests() {
    print_info "Starting comprehensive test suite..."
    
    # Run formatting check
    run_fmt_check
    
    # Run clippy
    run_clippy
    
    # Run tests based on type
    for test_type in "${TEST_TYPES[@]}"; do
        case "$test_type" in
            unit)
                run_unit_tests
                ;;
            integration)
                run_integration_tests
                ;;
            doc)
                run_doc_tests
                ;;
            bench)
                run_benchmarks
                ;;
            all)
                run_unit_tests
                run_integration_tests
                run_doc_tests
                run_benchmarks
                ;;
            *)
                print_warn "Unknown test type: $test_type"
                ;;
        esac
    done
    
    # Run coverage if requested
    if [[ "$COVERAGE" == true ]]; then
        run_coverage
    fi
    
    print_info "All tests completed successfully!"
}

main() {
    # Parse command line arguments
    parse_args "$@"
    
    # Check dependencies
    check_dependencies
    
    # Run tests
    run_all_tests
}

# Run main function
main "$@"