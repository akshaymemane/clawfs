# Contributing to ClawFS

Thank you for your interest in contributing to ClawFS! This document provides guidelines and instructions for contributing.

## Code of Conduct

By participating in this project, you agree to abide by our [Code of Conduct](CODE_OF_CONDUCT.md).

## How Can I Contribute?

### Reporting Bugs
- Check if the bug has already been reported in [Issues](https://github.com/clawfs-org/clawfs/issues)
- Use the bug report template
- Include steps to reproduce, expected behavior, and actual behavior
- Include system information (OS, Rust version, etc.)

### Suggesting Enhancements
- Check if the enhancement has already been suggested
- Use the feature request template
- Explain why this enhancement would be useful
- Include examples if applicable

### Pull Requests
1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Run tests (`cargo test`)
5. Ensure code passes formatting (`cargo fmt`) and linting (`cargo clippy`)
6. Commit your changes (`git commit -m 'Add amazing feature'`)
7. Push to your branch (`git push origin feature/amazing-feature`)
8. Open a Pull Request

## Development Setup

### Prerequisites
- Rust 1.70+ (install via [rustup](https://rustup.rs/))
- Git

### Building from Source
```bash
# Clone the repository
git clone https://github.com/clawfs-org/clawfs.git
cd clawfs

# Build the project
cargo build

# Run tests
cargo test

# Run linter
cargo clippy

# Format code
cargo fmt
```

### Running Development Version
```bash
# From the project root
cargo run -- --help
```

## Coding Standards

### Rust Conventions
- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Use `cargo fmt` to format code
- Use `cargo clippy` to catch common mistakes
- Write documentation comments for public APIs

### Commit Messages
- Use the present tense ("Add feature" not "Added feature")
- Use the imperative mood ("Move cursor to..." not "Moves cursor to...")
- Limit the first line to 72 characters
- Reference issues and pull requests liberally

### Testing
- Write unit tests for new functionality
- Ensure existing tests pass
- Consider edge cases and error conditions
- Test on multiple platforms if possible

## Project Structure

```
clawfs/
├── crates/           # Workspace crates
├── docs/             # Documentation
├── examples/         # Example configurations
├── plugins/          # Built-in plugins
├── tests/            # Integration tests
└── scripts/          # Development scripts
```

## Documentation

- Update documentation when changing functionality
- Include examples in documentation
- Keep README.md up to date
- Document breaking changes

## Review Process

1. Pull requests require at least one review
2. All tests must pass
3. Code must follow project standards
4. Documentation must be updated
5. Breaking changes require discussion

## Getting Help

- Check the [documentation](docs/)
- Join our [Discord community](https://discord.gg/clawfs)
- Ask questions in [Discussions](https://github.com/clawfs-org/clawfs/discussions)

## Recognition

Contributors will be recognized in:
- The [CONTRIBUTORS.md](CONTRIBUTORS.md) file
- Release notes
- Project documentation

Thank you for contributing to ClawFS!