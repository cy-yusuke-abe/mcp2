# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust project named `mcp1` using the 2024 edition. Currently a minimal "Hello, world!" application with no external dependencies.

## Build and Development Commands

```bash
# Build the project
cargo build

# Build with optimizations (release mode)
cargo build --release

# Run the application
cargo run

# Run in release mode
cargo run --release

# Check code without building
cargo check

# Format code
cargo fmt

# Run linter
cargo clippy

# Run tests
cargo test

# Run a specific test
cargo test test_name

# Run tests with output
cargo test -- --nocapture

# Clean build artifacts
cargo clean
```

## Architecture

The project currently has a simple structure with a single entry point in `src/main.rs`. As the codebase grows, typical Rust project patterns apply:

- Binary crate with entry point in `src/main.rs`
- Additional modules can be added in `src/` directory
- Library code (if needed) would go in `src/lib.rs`
- Use Rust 2024 edition conventions and features
