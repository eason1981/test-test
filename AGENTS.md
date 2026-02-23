# AGENTS.md - Agent Guidelines for This Repository

## Project Overview

This is a Rust project using Cargo with tokio for async runtime. The codebase implements a Unix socket client-server communication example.

---

## Build, Lint, and Test Commands

### Building the Project

```bash
cargo build          # Compile in debug mode
cargo build --release # Compile in release mode
cargo check          # Type-check without full compilation
```

### Running Tests

```bash
cargo test           # Run all tests
cargo test <name>    # Run a single test by name
cargo test -- --nocapture  # Show print statements during tests
```

Example for running a single test:
```bash
cargo test my_test_function
```

### Linting and Formatting

```bash
cargo fmt            # Format code (run before committing)
cargo fmt -- --check # Check formatting without making changes
cargo clippy         # Run lints and static analysis
cargo clippy -- -D warnings  # Treat warnings as errors
```

### Documentation

```bash
cargo doc            # Build documentation
cargo doc --open     # Build and open in browser
```

---

## Code Style Guidelines

### General Principles

- Write idiomatic Rust using edition 2024 (per Cargo.toml)
- Keep functions small and focused (single responsibility)
- Use meaningful variable and function names
- Prefer explicitness over implicit behavior

### Formatting

- Run `cargo fmt` before committing
- Follow Rust standard style (4 spaces for indentation)
- Use visual delimiters for multi-line expressions
- Maximum line length: 100 characters (default rustfmt)

### Imports

```rust
// Order: std → external crates → local modules
use std::collections::HashMap;
use tokio::net::UnixListener;
use crate::server::SOCKET_PATH;
```

- Avoid wildcard imports (`use foo::*`)
- Group imports by crate, use `use` statements
- Use absolute paths for project modules (`crate::`)

### Naming Conventions

| Element | Convention | Example |
|---------|------------|---------|
| Variables | snake_case | `let user_count = 0;` |
| Functions | snake_case | `fn calculate_total() {}` |
| Structs | PascalCase | `struct UserProfile {}` |
| Enums | PascalCase | `enum Status { Active, Inactive }` |
| Constants | SCREAMING_SNAKE_CASE | `const MAX_RETRIES: u32 = 3;` |
| Traits | PascalCase | `trait Serializable {}` |

### Error Handling

- Use `Result<T, E>` for fallible operations
- Prefer `?` operator over manual `match` for propagation
- Use `Box<dyn std::error::Error>` for simple cases, or custom error types for complex scenarios

```rust
// Good - async function with boxed error
pub async fn start_server() -> Result<(), Box<dyn std::error::Error>> {
    let listener = UnixListener::bind(path)?;
    Ok(())
}

// Good - client function with specific error
pub async fn connect_and_send(msg: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut stream = UnixStream::connect(SOCKET_PATH).await?;
    Ok(response)
}
```

### Async/Await Patterns

- Use `#[tokio::main]` for the main async entry point
- Prefer `tokio::spawn` for concurrent tasks
- Use `tokio::time::sleep` for delays instead of `std::thread::sleep`
- Handle async I/O with `tokio::io::{AsyncBufReadExt, AsyncWriteExt}`

```rust
#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        if let Err(e) = start_server().await {
            eprintln!("Server error: {}", e);
        }
    });
}
```

### Types and Generics

- Use explicit type annotations for public APIs
- Prefer generic functions over type-specific implementations
- Use trait bounds to express constraints
- Avoid `dyn` unless necessary (static dispatch is preferred)

```rust
fn process<T: Iterator<Item = i32>>(iter: T) -> i32 {
    iter.sum()
}
```

### Ownership and Borrowing

- Prefer borrowing over ownership when appropriate
- Use `&mut` sparingly and locally
- Use `Rc<RefCell<T>>` or `Arc<Mutex<T>>` for shared mutable state only when needed

### Testing

- Write unit tests in `tests/` module or alongside source with `#[cfg(test)]`
- Use descriptive test names: `#[test] fn test_something_behavior()`
- Use `assert_eq!` for equality assertions with descriptive messages

```rust
#[test]
fn test_server_responds_pong() {
    let result = connect_and_send("ping").await;
    assert_eq!(result.unwrap(), "pong");
}
```

### Documentation

- Document public APIs with `///` doc comments
- Include examples in doc comments using `rust` code blocks
- Document `unsafe` functions with safety contracts
- Use `//!` for module-level documentation

---

## Dependencies

This project uses tokio with the following features:
- `rt-multi-thread` - Multi-threaded runtime
- `macros` - Procedural macros (`#[tokio::main]`)
- `net` - Networking support (Unix sockets)
- `io-util` - Async I/O utilities
- `time` - Time utilities

---

## Recommended Development Workflow

1. Run `cargo fmt` before committing
2. Run `cargo clippy` to catch common mistakes
3. Run `cargo test` to verify correctness
4. Run `cargo doc --open` to review public API documentation
