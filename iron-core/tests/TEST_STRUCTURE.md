# Test Structure Diagram

## Test Organization

```
iron-rust/
│
├── iron-macros/                    # Proc macro crate
│   ├── src/
│   │   ├── lib.rs                  # Main macro implementation
│   │   └── route_parser.rs         # Route parsing logic
│   │                               # Contains 6 embedded tests
│   └── tests/
│       ├── unit_tests.rs           # 16 standalone unit tests
│       │   ├── route_parsing_tests (8 tests)
│       │   ├── edge_case_tests (4 tests)
│       │   └── param_extraction_tests (4 tests)
│       │
│       └── fixtures/               # Example route structures
│           └── routes/
│               ├── index.rs        # GET /
│               ├── about.rs        # GET /about
│               ├── users/
│               │   └── [id].rs     # GET /users/:id
│               ├── blog/
│               │   └── [slug].rs   # GET /blog/:slug
│               └── shop/
│                   └── [category]/
│                       └── [id].rs # GET /shop/:category/:id
│
├── iron-core/                      # Runtime crate
│   ├── src/
│   │   ├── lib.rs
│   │   ├── router.rs
│   │   ├── server.rs
│   │   └── config.rs
│   │
│   └── tests/
│       ├── integration_tests.rs    # 16 HTTP integration tests
│       │   ├── Basic routing (11 tests)
│       │   │   ├── test_static_root_route
│       │   │   ├── test_static_nested_route
│       │   │   ├── test_dynamic_single_param
│       │   │   ├── test_dynamic_nested_param
│       │   │   ├── test_multiple_params
│       │   │   ├── test_404_not_found
│       │   │   ├── test_param_with_special_chars
│       │   │   ├── test_param_with_url_encoding
│       │   │   └── ...
│       │   ├── Error handling (2 tests)
│       │   ├── HTTP methods (2 tests)
│       │   ├── Route priority (1 test)
│       │   └── Utility tests (3 tests)
│       │
│       ├── edge_cases.rs           # 18 edge case tests
│       │   ├── special_characters (4 tests)
│       │   ├── deeply_nested_routes (2 tests)
│       │   ├── route_conflicts (2 tests)
│       │   ├── boundary_conditions (3 tests)
│       │   ├── query_params_and_fragments (2 tests)
│       │   ├── case_sensitivity (1 test)
│       │   ├── concurrent_requests (1 test)
│       │   └── utility tests (3 tests)
│       │
│       ├── test_utils.rs           # Test helper utilities
│       │   ├── create_test_router()
│       │   ├── read_body()
│       │   ├── TestRequest
│       │   └── TestResponse
│       │
│       └── README.md               # Integration test docs
│
├── .github/
│   └── workflows/
│       ├── test.yml                # Main CI workflow
│       │   ├── Matrix: Ubuntu, macOS, Windows
│       │   ├── Rust: Stable, Nightly
│       │   ├── Unit tests
│       │   ├── Integration tests
│       │   ├── Coverage (Codecov)
│       │   ├── Linting (clippy)
│       │   └── Documentation
│       │
│       └── nightly.yml             # Nightly comprehensive tests
│           ├── All tests with all features
│           ├── Stress testing (10 iterations)
│           ├── Memory leak detection (Valgrind)
│           ├── Benchmarks
│           ├── Security audit
│           └── Dependency checks
│
├── Makefile                        # Test automation
│   ├── test commands (10+ targets)
│   ├── quality checks (5 targets)
│   ├── coverage generation
│   └── ci simulation
│
├── TESTING.md                      # Comprehensive guide (500+ lines)
└── TEST_SUMMARY.md                 # This summary
```

## Test Flow Diagram

```
┌─────────────────────────────────────────────────────────┐
│                    Developer Workflow                    │
└─────────────────────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────┐
│  Write Code / Make Changes                              │
└─────────────────────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────┐
│  Run Tests Locally                                      │
│  $ make test                                            │
│  $ cargo test --workspace                               │
└─────────────────────────────────────────────────────────┘
                            │
                ┌───────────┴───────────┐
                ▼                       ▼
    ┌──────────────────┐    ┌──────────────────┐
    │  Unit Tests      │    │  Integration     │
    │  (iron-macros)   │    │  Tests           │
    │                  │    │  (iron-core)     │
    │  • Route parsing │    │  • HTTP requests │
    │  • Param extract │    │  • Status codes  │
    │  • Edge cases    │    │  • Body content  │
    └──────────────────┘    └──────────────────┘
                │                       │
                └───────────┬───────────┘
                            ▼
                ┌──────────────────────┐
                │  All Tests Pass?     │
                └──────────────────────┘
                    │           │
                    ▼ Yes       ▼ No
            ┌────────────┐   Fix Issues
            │   Commit   │        │
            └────────────┘        │
                    │             │
                    │◄────────────┘
                    ▼
            ┌────────────┐
            │  Push to   │
            │   GitHub   │
            └────────────┘
                    │
                    ▼
┌─────────────────────────────────────────────────────────┐
│                  GitHub Actions CI/CD                    │
└─────────────────────────────────────────────────────────┘
                    │
        ┌───────────┼───────────┐
        ▼           ▼           ▼
    Ubuntu      macOS      Windows
        │           │           │
        └───────────┼───────────┘
                    ▼
        ┌──────────────────────┐
        │  All Tests Pass?     │
        └──────────────────────┘
                    │
                    ▼ Yes
        ┌──────────────────────┐
        │   Generate Coverage  │
        │   Upload to Codecov  │
        └──────────────────────┘
                    │
                    ▼
        ┌──────────────────────┐
        │   Run Clippy Lints   │
        └──────────────────────┘
                    │
                    ▼
        ┌──────────────────────┐
        │   Check Docs Build   │
        └──────────────────────┘
                    │
                    ▼
        ┌──────────────────────┐
        │    ✅ Success         │
        │   Ready to Merge     │
        └──────────────────────┘
```

## Test Categories

### 1. Unit Tests (Route Parsing)
**Purpose:** Validate route path parsing logic

```
File Path Input              Expected Output
───────────────────         ────────────────
routes/index.rs         →   /
routes/about.rs         →   /about
routes/users/[id].rs    →   /users/:id
routes/blog/[slug].rs   →   /blog/:slug
routes/shop/[cat]/[id]  →   /shop/:cat/:id
```

### 2. Integration Tests (HTTP Routing)
**Purpose:** Validate end-to-end HTTP request handling

```
HTTP Request               Expected Response
────────────────          ──────────────────
GET /                  →  200 OK + "Home Page"
GET /about             →  200 OK + "About Page"
GET /users/123         →  200 OK + "User: 123"
GET /blog/my-post      →  200 OK + "Blog Post: my-post"
GET /shop/elec/456     →  200 OK + "Product: 456 in elec"
GET /nonexistent       →  404 NOT FOUND
POST /about            →  405 METHOD NOT ALLOWED
```

### 3. Edge Case Tests
**Purpose:** Validate robustness and error handling

```
Test Scenario                    Expected Behavior
──────────────────────          ─────────────────
Unicode in params               Properly decoded
Very long params (1000+ chars)  Handled correctly
Empty route segments (//)       Graceful 404 or normalize
Concurrent requests (10x)       All succeed
Query params (?key=val)         Not interfere with routing
Case sensitivity                Exact match required
Special chars (-, _, .)         Properly handled
```

## Test Utilities

```
test_utils.rs
│
├── create_test_router()
│   └── Returns pre-configured Router with example routes
│
├── read_body(response)
│   └── Extracts response body as String
│
├── TestRequest
│   ├── get(uri) → Self
│   ├── post(uri) → Self
│   └── send(router) → TestResponse
│
└── TestResponse
    ├── status() → StatusCode
    ├── text() → String
    ├── assert_status(code)
    └── assert_contains(text)
```

## Quick Reference Commands

```bash
# Run all tests
cargo test --workspace
make test

# Run specific test suite
cargo test --package iron-macros     # Unit tests
cargo test --package iron-core       # Integration tests

# Run specific test file
cargo test --test unit_tests         # Unit tests file
cargo test --test integration_tests  # Integration file
cargo test --test edge_cases         # Edge cases file

# Run specific test
cargo test test_dynamic_single_param

# With output
cargo test -- --nocapture

# CI simulation
make ci

# Coverage
make test-coverage
```

## Test Success Criteria

✅ All tests must pass
✅ No compilation warnings
✅ No clippy warnings
✅ Cross-platform compatibility
✅ Fast execution (<10s total)
✅ Clear test names
✅ Good error messages
✅ Isolated tests (no shared state)
