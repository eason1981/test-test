# AGENTS.md - Agent Guidelines for This Repository

## Project Overview

This is a Rust project using Cargo. The codebase follows standard Rust idioms and conventions.

---

## Build, Lint, and Test Commands

### Building the Project

```bash
cargo build          # Compile the project in debug mode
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

- Write idiomatic Rust using the 2024 edition (per Cargo.toml)
- Keep functions small and focused (single responsibility)
- Use meaningful variable and function names
- Prefer explicitness over implicit behavior

### Formatting

- Run `cargo fmt` before committing
- Follow Rust standard style (4 spaces for indentation)
- Use visual delimiters for multi-line expressions (e.g., align with closing delimiter)
- Maximum line length: 100 characters (default rustfmt)

### Imports

```rust
// Order: std → external crates → local modules
use std::collections::HashMap;
use serde::Deserialize;
use crate::module::MyStruct;
```

- Avoid wildcard imports (`use foo::*`)
- Group imports by crate, use `use` statements (not `mod` + paths)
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
| Types | PascalCase | `type Result<T> = std::result::Result<T, Error>;` |

### Error Handling

- Use `Result<T, E>` for fallible operations
- Prefer `?` operator over manual `match` for propagation
- Create custom error types using `thiserror` or `anyhow` for complex error handling
- Include context in errors using `context()` or custom error messages

```rust
// Good
fn read_config() -> Result<Config, ConfigError> {
    let content = std::fs::read_to_string("config.toml")?;
    Ok(toml::from_str(&content)?)
}

// Bad
fn read_config() -> Result<Config, ()> {
    // ... cryptic error handling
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
- Prefer value semantics (Copy/Clone) for simple types

### Testing

- Write unit tests in `tests/` module or alongside source with `#[cfg(test)]`
- Use descriptive test names: `#[test] fn test_something_behavior()`
- Follow Arrange-Act-Assert pattern
- Test edge cases and error conditions

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_input_returns_zero() {
        let result = calculate_sum(&[]);
        assert_eq!(result, 0);
    }
}
```

### Documentation

- Document public APIs with `///` doc comments
- Include examples in doc comments using ```rust
```
 blocks
- Document `unsafe` functions with safety contracts
- Use `//!` for module-level documentation

---

## Recommended Development Workflow

1. Run `cargo fmt` before committing
2. Run `cargo clippy` to catch common mistakes
3. Run `cargo test` to verify correctness
4. Run `cargo doc --open` to review public API documentation

---

## Additional Notes

- This project uses Rust edition 2024
- No external dependencies are currently configured
- Extend Cargo.toml with `[dev-dependencies]` for testing (e.g., `tokio`, `mockall`)
- Consider adding `rust-toolchain.toml` for consistent Rust version across team
