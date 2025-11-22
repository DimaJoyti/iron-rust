# Iron Framework - Test Suite Documentation

Comprehensive testing documentation for Iron's file-based routing system.

## Overview

Iron includes a complete test suite covering:
- Unit tests for route path parsing
- Integration tests for HTTP routing
- Edge case testing for robustness
- CI/CD automation for continuous quality

## Quick Start

```bash
# Run all tests
cargo test

# Or use the Makefile
make test

# Run specific test suites
make test-unit           # Unit tests only
make test-integration    # Integration tests only
make test-verbose        # Tests with output
make test-coverage       # Generate coverage report
```

## Test Organization

```
iron-rust/
├── iron-macros/
│   ├── src/
│   │   ├── lib.rs           # Proc macro implementation
│   │   └── route_parser.rs  # Route parsing logic with tests
│   └── tests/
│       ├── unit_tests.rs    # Standalone unit tests
│       └── fixtures/        # Test route examples
│           └── routes/
│               ├── index.rs        # / route
│               ├── about.rs        # /about route
│               ├── users/[id].rs   # /users/:id route
│               ├── blog/[slug].rs  # /blog/:slug route
│               └── shop/[category]/[id].rs  # Multi-param
│
├── iron-core/
│   └── tests/
│       ├── integration_tests.rs  # HTTP integration tests
│       ├── edge_cases.rs         # Edge case testing
│       ├── test_utils.rs         # Test helpers
│       └── README.md             # Test documentation
│
├── .github/
│   └── workflows/
│       ├── test.yml       # Main CI workflow
│       └── nightly.yml    # Nightly comprehensive tests
│
├── Makefile              # Test automation scripts
└── TESTING.md           # This file
```

## Test Coverage

### Unit Tests (50 tests total)

**Route Parsing** (16 tests)
- ✅ Static routes: `about.rs` → `/about`
- ✅ Root route: `index.rs` → `/`
- ✅ Single params: `users/[id].rs` → `/users/:id`
- ✅ Nested params: `blog/[slug].rs` → `/blog/:slug`
- ✅ Multiple params: `shop/[cat]/[id].rs` → `/shop/:cat/:id`
- ✅ Deep nesting: 5+ levels
- ✅ Mixed static/dynamic segments
- ✅ Parameter extraction and validation

**Edge Cases** (4 tests)
- ✅ Special characters (hyphens, underscores)
- ✅ Numeric segments
- ✅ Complex path structures
- ✅ Parameter name edge cases

### Integration Tests (34 tests)

**Basic Routing** (16 tests)
- ✅ Static root route (`GET /`)
- ✅ Static nested routes (`GET /about`)
- ✅ Dynamic single parameter (`GET /users/123`)
- ✅ Dynamic nested parameter (`GET /blog/my-post`)
- ✅ Multiple parameters (`GET /shop/electronics/456`)
- ✅ 404 handling for unknown routes
- ✅ Parameter extraction correctness
- ✅ URL encoding/decoding
- ✅ HTTP method validation
- ✅ Route priority (static before dynamic)

**Edge Cases** (18 tests)
- ✅ Special characters in routes and params
- ✅ Unicode in parameters
- ✅ Deep nesting (5+ levels)
- ✅ Route conflicts and priority
- ✅ Query parameters
- ✅ Case sensitivity
- ✅ Boundary conditions
- ✅ Concurrent requests
- ✅ Very long parameters
- ✅ Empty route segments

## Running Tests

### Command Line

```bash
# All tests
cargo test --workspace

# Specific package
cargo test --package iron-macros
cargo test --package iron-core

# Specific test file
cargo test --package iron-macros --test unit_tests
cargo test --package iron-core --test integration_tests
cargo test --package iron-core --test edge_cases

# Specific test function
cargo test test_dynamic_single_param
cargo test test_root_index

# With output
cargo test -- --nocapture

# With logging
RUST_LOG=debug cargo test

# Single-threaded (for debugging)
cargo test -- --test-threads=1
```

### Using Makefile

```bash
# Main test commands
make test              # Run all tests
make test-unit         # Unit tests only
make test-integration  # Integration tests only
make test-all          # All tests with all features
make test-verbose      # Tests with verbose output

# Specific packages
make test-macros       # Test iron-macros
make test-core         # Test iron-core
make test-cli          # Test iron-cli

# Quality checks
make lint              # Run clippy
make fmt               # Format code
make fmt-check         # Check formatting
make check             # Check without building

# Coverage and analysis
make test-coverage     # Generate HTML coverage report
make audit             # Security audit
make bench             # Run benchmarks

# CI simulation
make ci                # Run all CI checks locally
```

## Test Utilities

### `test_utils::create_test_router()`

Creates a router with example routes:
- `/` - Home page
- `/about` - About page
- `/users/:id` - User profile
- `/blog/:slug` - Blog post
- `/shop/:category/:id` - Product

```rust
let app = create_test_router();
```

### `test_utils::TestRequest`

Builder for test HTTP requests:

```rust
let response = TestRequest::get("/users/123")
    .send(app)
    .await;

response.assert_status(StatusCode::OK);
response.assert_contains("User: 123").await;
```

### `test_utils::read_body()`

Read response body as string:

```rust
let body = read_body(response).await;
assert!(body.contains("expected text"));
```

## CI/CD Integration

### GitHub Actions Workflows

**Main Test Workflow** (`.github/workflows/test.yml`)
- Runs on: Push to main/develop, Pull Requests
- Matrix: Ubuntu, macOS, Windows × Stable, Nightly
- Steps:
  - Unit tests
  - Integration tests
  - Full test suite
  - Code coverage (Ubuntu + Stable only)
  - Linting (clippy)
  - Documentation checks

**Nightly Tests** (`.github/workflows/nightly.yml`)
- Runs: Daily at midnight UTC
- Includes:
  - Comprehensive testing (all features)
  - Stress testing (10 iterations)
  - Memory leak detection (Valgrind)
  - Benchmarks
  - Security audit
  - Dependency checks

### Local CI Simulation

```bash
# Run same checks as CI
make ci

# Or manually:
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo doc --workspace --all-features --no-deps
```

## Writing New Tests

### Adding Unit Tests

1. Add tests to `iron-macros/tests/unit_tests.rs`:

```rust
#[test]
fn test_new_route_pattern() {
    let result = parse_route_path("routes/new/[pattern].rs");
    assert_eq!(result, "/new/:pattern");
}
```

2. Or add to `iron-macros/src/route_parser.rs` module:

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_feature() {
        // test code
    }
}
```

### Adding Integration Tests

Add to `iron-core/tests/integration_tests.rs`:

```rust
#[tokio::test]
async fn test_new_feature() {
    let app = create_test_router();

    let response = TestRequest::get("/path")
        .send(app)
        .await;

    response.assert_status(StatusCode::OK);
    response.assert_contains("expected").await;
}
```

### Adding Test Fixtures

Add route files to `iron-macros/tests/fixtures/routes/`:

```rust
// routes/new_feature.rs
use axum::response::Html;

pub async fn handler() -> Html<&'static str> {
    Html("<h1>New Feature</h1>")
}
```

## Test Performance

Expected execution times:
- Unit tests: <1 second
- Integration tests: <5 seconds
- Edge case tests: <3 seconds
- Full test suite: <10 seconds
- Coverage generation: <30 seconds

If tests are slower:
1. Check for network calls (should be mocked)
2. Reduce test data size
3. Use `cargo test -- --test-threads=N` for parallelization
4. Profile with `cargo flamegraph`

## Code Coverage

Generate coverage report:

```bash
# Install tarpaulin
cargo install cargo-tarpaulin

# Generate HTML report
make test-coverage

# Or manually
cargo tarpaulin --workspace --out Html --output-dir coverage

# Open report
open coverage/index.html
```

Coverage uploaded to Codecov on CI for pull requests.

## Debugging Tests

### Enable Logging

```bash
RUST_LOG=debug cargo test
RUST_LOG=iron=trace cargo test
```

### Run Single Test

```bash
cargo test test_name -- --nocapture --test-threads=1
```

### Check Without Running

```bash
cargo test --no-run
```

### Use `dbg!` Macro

```rust
#[test]
fn test_something() {
    let value = compute();
    dbg!(&value);  // Print debug output
    assert_eq!(value, expected);
}
```

## Common Issues

### Test Compilation Errors

```bash
# Check test compilation
cargo check --tests

# Check specific test file
cargo check --test integration_tests
```

### Test Failures

```bash
# Run with backtrace
RUST_BACKTRACE=1 cargo test

# Run with full backtrace
RUST_BACKTRACE=full cargo test
```

### Flaky Tests

- Check for race conditions in concurrent tests
- Ensure tests are isolated (no shared state)
- Use deterministic test data
- Avoid time-dependent assertions

## Best Practices

1. **Test Naming**: Use descriptive names: `test_dynamic_single_param_extraction`
2. **Arrange-Act-Assert**: Structure tests clearly
3. **One Assertion Per Test**: Focus on single behavior
4. **Test Data**: Use realistic but minimal test data
5. **Cleanup**: Tests should clean up after themselves
6. **Independence**: Tests should not depend on each other
7. **Speed**: Keep tests fast (<1s each)
8. **Coverage**: Aim for >80% code coverage

## Future Test Coverage

Planned additions:
- ⏳ Catch-all routes (`[...rest]`)
- ⏳ Optional parameters (`[[id]]`)
- ⏳ Route groups and nesting
- ⏳ Middleware integration testing
- ⏳ WebSocket route testing
- ⏳ SSR-specific route handling
- ⏳ API route testing helpers
- ⏳ Performance benchmarks
- ⏳ Load testing
- ⏳ Fuzz testing

## Contributing

When adding features:
1. ✅ Write tests first (TDD)
2. ✅ Ensure all tests pass locally
3. ✅ Update test documentation
4. ✅ Run `make ci` before submitting PR
5. ✅ Add integration tests for new routes
6. ✅ Add edge cases for complex logic

## Resources

- [Axum Testing Guide](https://docs.rs/axum/latest/axum/testing/index.html)
- [Tokio Testing](https://tokio.rs/tokio/topics/testing)
- [Rust Book - Testing](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Tower Testing](https://docs.rs/tower/latest/tower/test/index.html)

## License

MIT OR Apache-2.0 (same as project)
