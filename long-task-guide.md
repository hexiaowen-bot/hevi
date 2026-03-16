# hevi - Long Task Worker Guide

**Project**: hevi - 分布式设备管理与并行任务执行系统  
**Language**: Rust  
**Framework**: Leptos (Web), Axum (API), Tokio (Async)  
**Date**: 2025-03-16

---

## Quick Reference

### Environment Commands

**Rust Environment**:
```bash
# Verify Rust installation
rustc --version
cargo --version

# No virtualenv needed for Rust - cargo handles dependencies
```

**Test Execution**:
```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p hevi-core
cargo test -p hevi-device

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

**Coverage (tarpaulin)**:
```bash
# Install tarpaulin (once)
cargo install cargo-tarpaulin

# Run coverage
cargo tarpaulin --out Html --out Stdout

# Coverage for specific crate
cargo tarpaulin -p hevi-core --out Html
```

**Mutation Testing (cargo-mutants)**:
```bash
# Install cargo-mutants (once)
cargo install cargo-mutants

# Run mutation testing
cargo mutants

# Run on specific crate
cargo mutants -p hevi-core

# Show results
cargo mutants --list
```

### Service Commands

See `env-guide.md` for detailed service lifecycle commands.

**Quick Start**:
```bash
# Build the project
cargo build --release

# Run server (single node)
./target/release/hevi server --config hevi.toml

# Verify health
curl http://localhost:8080/health
```

### Config Management

**Configuration File** (`hevi.toml`):
```toml
[server]
bind = "0.0.0.0:8080"

[storage]
database_url = "sqlite://data/hevi.db"

[cluster]
enabled = false
```

**Environment Variables** (optional, override config file):
```bash
export HEVI_SERVER_BIND="0.0.0.0:8080"
export HEVI_STORAGE_DATABASE_URL="sqlite://data/hevi.db"
```

---

## Worker Workflow

### 1. Orient

**Check Current State**:
```bash
# Read current progress
cat task-progress.md

# Check feature list
python scripts/check_st_readiness.py feature-list.json

# List all features
python scripts/validate_features.py feature-list.json
```

**Identify Next Feature**:
1. Find features with `status: "failing"`
2. Check dependencies are satisfied
3. Select highest priority feature

### 2. Bootstrap

**Environment Setup**:
```bash
# Verify Rust toolchain
rustc --version  # Should be >= 1.75

# Install required tools
cargo install cargo-tarpaulin
cargo install cargo-mutants

# Verify tools work
cargo test --help
cargo tarpaulin --version
cargo mutants --version
```

**Verify Feature Dependencies**:
```bash
# Check if required features are passing
python scripts/check_st_readiness.py feature-list.json
```

### 3. Config Gate

**Check Required Configs**:
```bash
python scripts/check_configs.py feature-list.json
```

**Set Missing Configs**:
```bash
# Edit config file
cp hevi.toml.example hevi.toml
vim hevi.toml

# Or set environment variables
export HEVI_LOG_LEVEL=debug
```

### 4. TDD Red

**Write Failing Test**:
```rust
// In crate's tests/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_should_do_something() {
        // Given
        let input = ...;
        
        // When
        let result = feature_function(input);
        
        // Then
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected);
    }
}
```

**Run Test (Should Fail)**:
```bash
cargo test test_feature_should_do_something
```

### 5. TDD Green

**Implement Feature**:
```rust
// Minimal implementation to pass test
pub fn feature_function(input: Input) -> Result<Output, Error> {
    // Implementation
}
```

**Run Test (Should Pass)**:
```bash
cargo test test_feature_should_do_something
```

### 6. Coverage Gate

**Run Coverage**:
```bash
cargo tarpaulin --out Stdout
```

**Check Thresholds**:
- Line coverage >= 80%
- Branch coverage >= 70%

**If Below Threshold**:
- Add more test cases
- Test edge cases
- Test error paths

### 7. TDD Refactor

**Refactor While Keeping Tests Green**:
```bash
# Run all tests
cargo test

# Run clippy for code quality
cargo clippy -- -D warnings

# Format code
cargo fmt
```

### 8. Mutation Gate

**Run Mutation Testing**:
```bash
cargo mutants
```

**Check Threshold**:
- Mutation score >= 70%

**If Below Threshold**:
- Review surviving mutants
- Add tests to catch mutations
- Run again: `cargo mutants`

### 9. UI Functional Testing (Chrome DevTools MCP)

For UI features (`"ui": true` in feature-list.json):

**Prerequisites**:
```bash
# Start server first
cargo run --release -- server --config hevi.toml

# Verify server is running
curl http://localhost:8080/health
```

**UI Test Steps** (for each UI feature):
1. Navigate to `ui_entry` path
2. Verify expected elements are present
3. Perform user interactions (click, input, select)
4. Verify state changes and feedback
5. Check browser console for errors
6. Verify no broken images or resources

**Example UI Verification**:
```
[devtools] Navigate to /devices
→ EXPECT: Device table with columns: Name, IP, Status, Actions
→ EXPECT: Status column shows colored badges (green=online, gray=offline)
→ EXPECT: "Discover Devices" button is visible and clickable

[devtools] Click "Discover Devices" button
→ EXPECT: Discovery modal appears with progress bar
→ EXPECT: Progress updates in real-time
→ EXPECT: On completion, modal closes and new devices appear in table

[devtools] Click on device row with "online" status
→ EXPECT: Device detail panel slides in from right
→ EXPECT: Panel shows device info, tabs: Overview, Tasks, Logs
→ EXPECT: No console errors
```

**UI Test Checklist**:
- [ ] Page loads without console errors
- [ ] All interactive elements respond to clicks
- [ ] Forms validate input and show errors
- [ ] Loading states are shown during async operations
- [ ] Empty states are handled gracefully
- [ ] Responsive layout works on different screen sizes

### 10. Verification Enforcement

**Full Verification**:
```bash
# 1. Build
cargo build --release

# 2. Test
cargo test

# 3. Coverage
cargo tarpaulin --out Stdout

# 4. Mutation
cargo mutants

# 5. Lint
cargo clippy -- -D warnings

# 6. Format check
cargo fmt -- --check

# 7. UI Tests (if applicable)
# Use Chrome DevTools MCP for UI feature verification
```

### 11. Code Review

**Self-Review Checklist**:
- [ ] Tests cover happy path and error cases
- [ ] Code follows Rust idioms
- [ ] No unwrap() in production code (use ?)
- [ ] Proper error handling with thiserror
- [ ] Documentation comments for public APIs
- [ ] No clones() in hot paths (use references)

### 12. Examples

**Add Usage Example** (if applicable):
```rust
// examples/basic_usage.rs
use hevi_core::*;

fn main() {
    // Example code showing feature usage
}
```

### 13. Persist

**Update Feature Status**:
```bash
# Edit feature-list.json
# Change status from "failing" to "passing"
```

**Update Progress**:
```bash
# Edit task-progress.md
# Add session entry
```

**Git Commit**:
```bash
git add .
git commit -m "feat: implement [feature-name]

- Add [feature] with tests
- Coverage: XX%
- Mutation: XX%

Refs: feature #[id]"
```

---

## Critical Rules

### Must Do

1. **Always run tests before committing**: `cargo test`
2. **Always check coverage**: `cargo tarpaulin`
3. **Always run mutation testing**: `cargo mutants`
4. **Always handle errors**: Use `Result<T, E>` not `unwrap()`
5. **Always document public APIs**: `///` doc comments
6. **Always check clippy**: `cargo clippy -- -D warnings`

### Must Not Do

1. **Never commit failing tests** (except in TDD Red phase)
2. **Never use `unwrap()` or `expect()` in production code**
3. **Never ignore errors with `let _ =`**
4. **Never break existing tests**
5. **Never skip mutation testing**
6. **Never commit without running full verification**

### Quality Gates

| Gate | Command | Threshold |
|------|---------|-----------|
| Tests | `cargo test` | 100% pass |
| Line Coverage | `cargo tarpaulin` | >= 80% |
| Branch Coverage | `cargo tarpaulin` | >= 70% |
| Mutation Score | `cargo mutants` | >= 70% |
| Lint | `cargo clippy` | 0 warnings |
| Format | `cargo fmt --check` | 0 issues |

---

## Project Structure

```
hevi/
├── Cargo.toml              # Workspace definition
├── crates/
│   ├── hevi-core/          # Core types and errors
│   ├── hevi-storage/       # SQLite storage
│   ├── hevi-device/        # Device management
│   ├── hevi-task/          # Task scheduling
│   ├── hevi-agent/         # Agent execution
│   ├── hevi-cluster/       # Raft cluster
│   ├── hevi-api/           # REST/gRPC API
│   ├── hevi-web/           # Leptos frontend
│   └── hevi-cli/           # CLI tool
├── proto/                  # Protocol Buffers
├── scripts/                # Helper scripts
├── docs/
│   ├── plans/              # SRS, Design, UCD
│   ├── test-cases/         # ST test cases
│   └── templates/          # Document templates
├── examples/               # Usage examples
├── feature-list.json       # Task inventory
├── task-progress.md        # Session log
└── long-task-guide.md      # This file
```

---

## Common Commands

### Development

```bash
# Build all crates
cargo build

# Build release
cargo build --release

# Check compilation without building
cargo check

# Run specific crate
cargo run -p hevi-cli -- --help

# Watch mode (requires cargo-watch)
cargo watch -x test
```

### Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Run tests in specific crate
cargo test -p hevi-core

# Run ignored tests
cargo test -- --ignored
```

### Coverage

```bash
# Generate HTML report
cargo tarpaulin --out Html

# View report
open tarpaulin-report.html

# Coverage for specific crate
cargo tarpaulin -p hevi-core --out Stdout
```

### Mutation

```bash
# Run mutation testing
cargo mutants

# Run on specific crate
cargo mutants -p hevi-core

# List mutants without running
cargo mutants --list

# Check results
cat mutants.out
```

### Documentation

```bash
# Generate docs
cargo doc --open

# Generate with private items
cargo doc --document-private-items
```

---

## Troubleshooting

### Build Issues

**Problem**: Compilation fails
```bash
# Clean and rebuild
cargo clean
cargo build

# Update dependencies
cargo update

# Check for locked dependencies
cargo tree
```

**Problem**: Linker errors
```bash
# Install required system libraries
# Fedora:
sudo dnf install openssl-devel sqlite-devel

# Ubuntu:
sudo apt-get install libssl-dev libsqlite3-dev
```

### Test Issues

**Problem**: Tests timeout
```bash
# Increase test timeout
cargo test -- --timeout 300

# Run single-threaded
cargo test -- --test-threads=1
```

**Problem**: Coverage fails
```bash
# Install dependencies
cargo install cargo-tarpaulin

# Run with verbose output
cargo tarpaulin --verbose
```

### Mutation Issues

**Problem**: Too many mutants
```bash
# Focus on specific crate
cargo mutants -p hevi-core

# Exclude specific files
cargo mutants --exclude src/generated/
```

---

## References

- **SRS**: `docs/plans/2025-03-16-hevi-srs.md`
- **Design**: `docs/plans/2025-03-16-hevi-design.md`
- **UCD**: `docs/plans/2025-03-16-hevi-ucd.md`
- **Feature List**: `feature-list.json`
- **Progress**: `task-progress.md`

---

**Document Version**: 1.0  
**Last Updated**: 2025-03-16


*by long task skill*
