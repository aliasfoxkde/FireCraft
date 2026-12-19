# Contributing to FireCraft

Thank you for your interest in contributing to FireCraft!

## How to Contribute

### Reporting Bugs

- Use the GitHub issue tracker
- Check if the bug has already been reported
- Include a clear description, steps to reproduce, and expected behavior
- Include your environment (OS, Rust version, etc.)

### Suggesting Features

- Use the GitHub issue tracker with the "feature request" template
- Explain the use case and why it would be useful
- Be open to discussion and feedback

### Pull Requests

1. Fork the repository
2. Create a feature branch from `main`
3. Make your changes with clear, focused commits
4. Add tests for new functionality
5. Ensure all tests pass: `cargo test --offline`
6. Run formatting: `cargo fmt --all`
7. Run lints: `cargo clippy --offline --all-targets -- -D warnings`
8. Submit a pull request with a clear description

## Development Setup

```bash
# Clone the repository
git clone https://github.com/aliasfoxkde/FireCraft.git
cd FireCraft

# Build
cargo build

# Run tests
cargo test --offline

# Run the app
cargo run --manifest-path app/Cargo.toml
```

## Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Follow Clippy lints (`cargo clippy`)
- Write clear commit messages (conventional commits preferred)
- Add tests for new functionality
- Update documentation as needed

## License

By contributing to FireCraft, you agree that your contributions will be licensed under the Apache License 2.0.
