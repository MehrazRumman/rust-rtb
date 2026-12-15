# Contributing to rust-rtb

Thank you for your interest in contributing to rust-rtb! This document provides guidelines for contributing to this OpenRTB 2.5 implementation in Rust.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR-USERNAME/rust-rtb.git`
3. Create a new branch for your changes: `git checkout -b feature/your-feature-name`

## Development Guidelines

### Code Style

- Follow standard Rust conventions and idioms
- Format with `cargo fmt` and keep `cargo clippy` clean
- Add doc comments for public types, fields and functions
- Name fields in snake_case and use `#[serde(rename = "...")]` for the spec's wire key
- Keep functions focused and concise

### Testing

- Write unit tests for new functionality
- Ensure all tests pass before submitting a PR
- Use table-driven tests where appropriate
- Add new objects or fields to the round-trip test in `tests/roundtrip.rs`

### Documentation

- Update documentation for any new or modified functionality
- Include runnable examples in doc comments
- Keep the README.md up to date
- Add an entry to CHANGELOG.md under "Unreleased"

## Pull Request Process

1. Update tests and documentation
2. Run all checks locally
3. Ensure your code follows the project's style
4. Create a Pull Request with a clear title and description
5. Link any relevant issues
6. Wait for review and address any feedback

## Checks

To run the same checks as CI:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Reporting Issues

- Use the GitHub issue tracker
- Include clear steps to reproduce bugs
- Provide version information
- Include relevant code samples

## OpenRTB 2.5 Compliance

- Ensure all changes comply with the OpenRTB 2.5 specification
- Reference the relevant section of the spec in comments
- Maintain backward compatibility where possible

## License

By contributing to rust-rtb, you agree that your contributions will be licensed under the project's license.

## Questions?

Feel free to open an issue for any questions about contributing to the project.
