# Iron Routing Tests

Comprehensive test suite for Iron's file-based routing system.

## Test Structure

```
iron-core/tests/
├── integration_tests.rs  # Full HTTP integration tests
├── test_utils.rs         # Test helpers and utilities
└── README.md            # This file

iron-macros/tests/
├── unit_tests.rs        # Route parsing unit tests
└── fixtures/            # Example route structures
    └── routes/
        ├── index.rs     # Root route: /
        ├── about.rs     # Static: /about
        ├── users/
        │   └── [id].rs  # Dynamic: /users/:id
        ├── blog/
        │   └── [slug].rs # Dynamic: /blog/:slug
        └── shop/
            └── [category]/
                └── [id].rs # Multi-param: /shop/:category/:id
```

## Running Tests

### All Tests
```bash
cargo test
```

### Unit Tests Only
```bash
cargo test --package iron-macros --lib
```

### Integration Tests Only
```bash
cargo test --package iron-core --test integration_tests
```

### Specific Test
```bash
cargo test test_dynamic_single_param
```

### With Output
```bash
cargo test -- --nocapture
```

## Test Categories

### 1. Unit Tests (iron-macros)

**Route Path Parsing**
- `test_root_index` - index.rs → /
- `test_static_route` - about.rs → /about
- `test_single_param` - users/[id].rs → /users/:id
- `test_nested_param` - blog/[slug].rs → /blog/:slug
- `test_multiple_params` - shop/[category]/[id].rs → /shop/:category/:id

**Edge Cases**
- Special characters in route names
- Numeric segments in paths
- Mixed static and dynamic segments
- Deep nesting (3+ levels)

**Parameter Extraction**
- Extract param names from brackets
- Multiple param extraction
- Param name validation

### 2. Integration Tests (iron-core)

**Basic Routing**
- `test_static_root_route` - GET / returns 200
- `test_static_nested_route` - GET /about returns 200
- `test_dynamic_single_param` - GET /users/123 extracts id
- `test_dynamic_nested_param` - GET /blog/slug extracts slug
- `test_multiple_params` - GET /shop/cat/id extracts both

**Error Handling**
- `test_404_not_found` - Unknown routes return 404
- `test_empty_param` - /users/ without id returns 404
- `test_missing_trailing_slash` - Trailing slash handling

**Parameter Handling**
- `test_param_with_special_chars` - Hyphens, underscores work
- `test_param_with_url_encoding` - URL-encoded params decoded

**HTTP Methods**
- `test_get_method` - GET requests work
- `test_post_not_allowed` - Unhandled methods return 405

**Route Priority**
- `test_static_over_dynamic` - Static routes match first

## Test Utilities

### `test_utils::create_test_router()`
Creates a router with example routes for testing.

```rust
let app = create_test_router();
```

### `test_utils::TestRequest`
Builder for test HTTP requests.

```rust
let response = TestRequest::get("/users/123")
    .send(app)
    .await;
```

### `test_utils::TestResponse`
Wrapper for asserting on responses.

```rust
response.assert_status(StatusCode::OK);
response.assert_contains("User: 123").await;
```

### `test_utils::read_body()`
Read response body as string.

```rust
let body = read_body(response).await;
assert!(body.contains("expected text"));
```

## Example Test

```rust
#[tokio::test]
async fn test_user_route() {
    // Create router
    let app = create_test_router();

    // Make request
    let response = TestRequest::get("/users/123")
        .send(app)
        .await;

    // Assert response
    response.assert_status(StatusCode::OK);
    response.assert_contains("User: 123").await;
}
```

## Test Coverage

### Covered
- ✅ Static route matching
- ✅ Single dynamic parameters
- ✅ Multiple dynamic parameters
- ✅ Nested routes
- ✅ 404 handling
- ✅ Parameter extraction
- ✅ URL encoding/decoding
- ✅ HTTP method validation

### Future Tests
- ⏳ Catch-all routes (`[...rest]`)
- ⏳ Optional parameters (`[[id]]`)
- ⏳ Route groups
- ⏳ Middleware integration
- ⏳ WebSocket routes
- ⏳ SSR route handling
- ⏳ API route testing
- ⏳ Performance benchmarks

## CI Integration

Tests run automatically on:
- Pull requests
- Push to main branch
- Nightly builds

See `.github/workflows/test.yml` for CI configuration.

## Debugging Tests

### Enable Logging
```bash
RUST_LOG=debug cargo test
```

### Run Single Test with Output
```bash
cargo test test_name -- --nocapture --test-threads=1
```

### Check Test Binary
```bash
cargo test --no-run
```

## Contributing

When adding new routing features:

1. **Add unit tests** in `iron-macros/tests/unit_tests.rs`
2. **Add integration tests** in `iron-core/tests/integration_tests.rs`
3. **Add fixtures** in `iron-macros/tests/fixtures/routes/`
4. **Update this README** with new test coverage
5. **Ensure all tests pass** before submitting PR

## Performance

Expected test execution time:
- Unit tests: <1s
- Integration tests: <5s
- Full suite: <10s

If tests are slower, investigate:
- Network calls (should be mocked)
- File I/O (use in-memory when possible)
- Large test data (reduce size)
- Async test overhead (batch requests)
