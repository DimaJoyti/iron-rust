# SSR (Server-Side Rendering) Test Suite

Comprehensive testing infrastructure for Leptos SSR implementation in the Iron framework.

## Overview

This test suite provides complete coverage of SSR functionality including:
- Component rendering
- Server functions
- Client hydration
- Full request/response flow
- Performance benchmarks

**Total Test Count:** 80+ tests across 7 modules

## Test Structure

```
tests/ssr/
├── mod.rs                    # Test module exports
├── test_utils.rs             # Shared utilities and fixtures
├── rendering_tests.rs        # Component SSR rendering (20 tests)
├── server_fn_tests.rs        # Server function handling (22 tests)
├── hydration_tests.rs        # Client hydration (14 tests)
├── integration_tests.rs      # Full E2E flow (15 tests)
├── component_tests.rs        # Component lifecycle (12 tests)
└── performance_tests.rs      # Benchmarks (8 tests)
```

## Running Tests

### Run All SSR Tests
```bash
cargo test --test ssr
```

### Run Specific Test Module
```bash
# Rendering tests
cargo test --test ssr rendering_tests

# Server function tests
cargo test --test ssr server_fn_tests

# Hydration tests
cargo test --test ssr hydration_tests

# Integration tests
cargo test --test ssr integration_tests

# Component tests
cargo test --test ssr component_tests

# Performance tests (use release mode)
cargo test --test ssr performance_tests --release
```

### Run Individual Test
```bash
cargo test --test ssr test_basic_component_ssr
```

### Run with Output
```bash
cargo test --test ssr -- --nocapture
```

## Test Modules

### 1. Rendering Tests (`rendering_tests.rs`)

Tests server-side rendering of Leptos components.

**20 Tests Including:**
- `test_basic_component_ssr` - Basic component rendering
- `test_component_with_props` - Props passing
- `test_nested_components` - Component nesting
- `test_component_list_rendering` - List rendering
- `test_html_escaping` - XSS prevention
- `test_error_boundary_rendering` - Error handling
- `test_streaming_ssr_initial_chunk` - Streaming SSR
- `test_ssr_renders_complete_html` - Full document
- `test_deeply_nested_components` - Edge case: deep nesting
- `test_unicode_content` - Edge case: Unicode support

### 2. Server Function Tests (`server_fn_tests.rs`)

Tests Leptos server functions with various parameter types.

**22 Tests Including:**
- `test_server_fn_basic_invocation` - Basic invocation
- `test_server_fn_with_string_param` - String parameters
- `test_server_fn_with_struct_param` - Complex types
- `test_server_fn_with_optional_param` - Option handling
- `test_server_fn_with_vec_param` - Collections
- `test_server_fn_response_serialization` - Response handling
- `test_server_fn_error_handling` - Error propagation
- `test_server_fn_database_access` - DB integration
- `test_server_fn_concurrent_calls` - Concurrency
- `test_server_fn_timeout` - Edge case: timeout handling

### 3. Hydration Tests (`hydration_tests.rs`)

Tests client-side hydration and state management.

**14 Tests Including:**
- `test_state_serialization_for_hydration` - State serialization
- `test_hydration_data_encoding` - Base64 encoding
- `test_client_rehydration` - Client deserialization
- `test_selective_hydration` - Partial hydration
- `test_hydration_mismatch_detection` - Mismatch handling
- `test_progressive_hydration` - Priority-based hydration
- `test_hydration_island_architecture` - Islands pattern
- `test_large_state_hydration` - Edge case: large state
- `test_concurrent_hydration` - Edge case: concurrent hydration

### 4. Integration Tests (`integration_tests.rs`)

Tests complete SSR request/response flow.

**15 Tests Including:**
- `test_full_ssr_request_flow` - End-to-end flow
- `test_navigation_between_routes` - Route navigation
- `test_dynamic_route_ssr` - Dynamic routes
- `test_static_asset_serving` - Asset serving
- `test_server_function_http_call` - Server function HTTP
- `test_hydration_data_included` - Hydration inclusion
- `test_concurrent_ssr_requests` - Edge case: concurrent requests
- `test_very_large_ssr_response` - Edge case: large responses
- `test_unicode_routes` - Edge case: Unicode routes

### 5. Component Tests (`component_tests.rs`)

Tests component lifecycle and behavior.

**12 Tests Including:**
- `test_component_mount` - Component mounting
- `test_component_update` - State updates
- `test_props_passing` - Props validation
- `test_event_handler_registration` - Event handlers
- `test_state_management` - State management
- `test_component_composition` - Component nesting
- `test_rapid_state_updates` - Edge case: rapid updates
- `test_concurrent_component_updates` - Edge case: concurrency

### 6. Performance Tests (`performance_tests.rs`)

Benchmarks and performance profiling.

**8 Tests Including:**
- `test_ssr_rendering_time_basic` - Basic rendering benchmark
- `test_ssr_rendering_time_complex` - Complex rendering
- `test_hydration_speed` - Hydration performance
- `test_memory_usage_component` - Memory profiling
- `test_concurrent_render_throughput` - Concurrent throughput
- `test_serialization_performance` - JSON performance
- `test_wasm_bundle_size_check` - Bundle size verification
- `test_state_updates_per_second` - Edge case: update throughput

### 7. Test Utilities (`test_utils.rs`)

Shared testing infrastructure.

**Components:**
- `TestServer` - Mock SSR server setup
- `TestDatabase` - Mock database for testing
- `ComponentTestHarness` - Component testing utilities
- `TestClient` - HTTP client for server functions
- `HtmlAssert` - HTML validation helpers
- `StateSerializer` - State serialization utilities
- `PerformanceMonitor` - Performance measurement
- `MockComponent` - Mock component for testing

## Test Utilities Usage

### TestServer Example
```rust
use super::test_utils::*;

let app = Router::new().route("/", get(handler));
let server = TestServer::new().with_router(app);
let response = server.get("/").await;

response.assert_status(StatusCode::OK);
let html = response.text().await;
assert!(html.contains("Expected"));
```

### ComponentTestHarness Example
```rust
let component = MockComponent::new("test", "Content");
let html = component.render();
let harness = ComponentTestHarness::new(html);

harness
    .assert_element_exists("div")
    .assert_text("Content");
```

### StateSerializer Example
```rust
let state = AppState { count: 42 };
let encoded = StateSerializer::serialize_for_hydration(&state);
let decoded: AppState = StateSerializer::deserialize_from_hydration(&encoded);
assert_eq!(state, decoded);
```

### PerformanceMonitor Example
```rust
let mut monitor = PerformanceMonitor::new();

monitor.measure("operation", || async {
    // Measured code
}).await;

let avg = monitor.average("operation").unwrap();
assert!(avg < Duration::from_millis(10));
```

## Performance Benchmarks

All performance tests run in release mode for accurate measurements:

```bash
cargo test --test ssr performance_tests --release
```

**Expected Performance:**
- Basic SSR rendering: <1ms
- Complex component (50 children): <10ms
- Hydration (1000 items): <5ms
- JSON serialization: <100μs per operation
- 100 concurrent renders: <100ms total
- WASM bundle: <1MB

## CI/CD Integration

SSR tests are automatically run in GitHub Actions:

**Workflows:**
- `.github/workflows/ssr-tests.yml` - Dedicated SSR test workflow
- `.github/workflows/test.yml` - Main test suite (includes SSR)

**Jobs:**
- `ssr-unit-tests` - All unit tests
- `ssr-integration-tests` - Integration tests
- `ssr-performance-tests` - Performance benchmarks
- `wasm-build` - WASM compilation verification

## Writing New Tests

### Test Template
```rust
#[tokio::test]
async fn test_my_feature() {
    // Arrange: Setup test data
    let component = MockComponent::new("test", "Content");

    // Act: Execute functionality
    let html = component.render();

    // Assert: Verify results
    let harness = ComponentTestHarness::new(html);
    harness.assert_text("Content");
}
```

### Best Practices

1. **Test Independence**: Each test should be independent and not rely on others
2. **Clear Names**: Use descriptive test names that explain what's being tested
3. **Arrange-Act-Assert**: Follow AAA pattern for clarity
4. **Edge Cases**: Include edge case tests in nested modules
5. **Performance**: Use `--release` for performance tests
6. **Async**: Use `#[tokio::test]` for async tests

## Test Coverage

**Current Coverage:** 80+ tests

**Coverage by Category:**
- Rendering: 20 tests (25%)
- Server Functions: 22 tests (27%)
- Hydration: 14 tests (17%)
- Integration: 15 tests (19%)
- Components: 12 tests (15%)
- Performance: 8 tests (10%)

**Edge Case Coverage:**
- Deep nesting scenarios
- Large data handling
- Unicode and special characters
- Concurrent operations
- Error recovery
- Performance under load

## Troubleshooting

### Tests Not Running
```bash
# Verify test structure
cargo test --test ssr -- --list

# Run with verbose output
cargo test --test ssr -- --nocapture

# Check for compilation errors
cargo build --tests
```

### Slow Test Execution
```bash
# Run tests in parallel (default)
cargo test --test ssr

# Run single-threaded for debugging
cargo test --test ssr -- --test-threads=1

# Use release mode for performance tests
cargo test --test ssr performance_tests --release
```

### Test Failures
1. Check test output for specific error
2. Run individual test: `cargo test --test ssr test_name`
3. Use `--nocapture` to see println! output
4. Check for environment dependencies (DB, etc.)

## Future Enhancements

**Planned Additions:**
- Browser-based E2E tests (Playwright/Selenium)
- Visual regression testing
- Accessibility testing (WCAG compliance)
- Load testing scenarios
- Memory leak detection
- Code coverage reporting

## Related Documentation

- [Database Testing Guide](../db/README.md)
- [Iron Framework README](../../../README.md)
- [Phase 3 Complete](../../../PHASE3_COMPLETE.md)
- [Leptos Documentation](https://leptos.dev)

## Contributing

When adding SSR functionality:
1. Write tests first (TDD)
2. Add tests to appropriate module
3. Update this README
4. Ensure all tests pass: `cargo test --test ssr`
5. Check performance: `cargo test --test ssr performance_tests --release`

## License

MIT OR Apache-2.0
