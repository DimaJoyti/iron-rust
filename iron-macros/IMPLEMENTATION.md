# File-Based Routing Implementation

## Overview

Complete implementation of Next.js-style file-based routing for Iron framework using Rust proc macros.

## Architecture

### Core Components

1. **`lib.rs`** - Main macro entry point
   - `generate_routes!()` proc macro
   - Route validation logic
   - Error handling with clear compile errors

2. **`route_gen.rs`** - Route discovery and code generation
   - `RouteInfo` struct for route metadata
   - `discover_routes()` - Recursive filesystem scanner
   - `generate_router_code()` - Axum router code generator
   - Path transformation logic

### Route Discovery Flow

```
generate_routes!() called
    ↓
Get CARGO_MANIFEST_DIR (crate root)
    ↓
Scan routes directory recursively
    ↓
Parse each .rs file:
  - Extract file path
  - Convert to HTTP path ([id] → :id)
  - Build module path (routes::blog::slug)
  - Determine HTTP method (GET/POST/etc)
    ↓
Validate routes (detect conflicts)
    ↓
Generate Axum Router code
```

### Path Transformations

| Input File | HTTP Path | Module Path |
|------------|-----------|-------------|
| `index.rs` | `/` | `routes` |
| `about.rs` | `/about` | `routes::about` |
| `[id].rs` | `/:id` | `routes::id` |
| `blog/[slug].rs` | `/blog/:slug` | `routes::blog::slug` |
| `users/[id]/posts.rs` | `/users/:id/posts` | `routes::users::id::posts` |

### Key Functions

#### `discover_routes(dir, root)`
- Recursively scans directory tree
- Finds all `.rs` files except `mod.rs`
- Returns `Vec<RouteInfo>` with route metadata

#### `build_paths(rel_path, root)`
- Converts filesystem path to:
  - HTTP path (`/blog/:slug`)
  - Module path (`routes::blog::slug`)
- Handles dynamic parameters `[param]`
- Sanitizes names for valid Rust identifiers

#### `generate_router_code(routes)`
- Generates Axum `Router::new()` call
- Adds `.route(path, method(handler))` for each route
- Uses `quote!` macro for code generation

#### `validate_routes(routes)`
- Detects duplicate routes (same path + method)
- Returns clear error messages
- Prevents runtime routing conflicts

## HTTP Method Detection

Current implementation checks handler function names:

```rust
pub async fn handler() -> ... // GET (default)
pub async fn post() -> ...     // POST
pub async fn put() -> ...      // PUT
pub async fn delete() -> ...   // DELETE
pub async fn patch() -> ...    // PATCH
```

## Generated Code Example

Input files:
```
src/routes/
  index.rs
  about.rs
  users/[id].rs
```

Generated code:
```rust
{
    use axum::Router;
    Router::new()
        .route("/", axum::routing::get(routes::index::handler))
        .route("/about", axum::routing::get(routes::about::handler))
        .route("/users/:id", axum::routing::get(routes::users::id::handler))
}
```

## Error Handling

### Compile-Time Errors

1. **Routes directory not found**
   ```
   error: Failed to discover routes: Routes directory not found: src/routes
   ```

2. **Route conflicts**
   ```
   error: Route validation failed: Route conflict: GET /users/:id is defined multiple times
   ```

3. **Invalid file paths**
   ```
   error: Failed to read directory /path/to/routes: Permission denied
   ```

### Runtime Behavior

- Zero runtime overhead
- All route discovery at compile time
- No filesystem access after compilation

## Testing

### Unit Tests (`route_gen.rs`)

- `test_convert_dynamic_segment()` - Parameter syntax conversion
- `test_sanitize_module_name()` - Module name sanitization
- `test_build_paths_*()` - Path transformation tests

### Integration Tests (`tests/unit_tests.rs`)

- Route parsing with various patterns
- Parameter extraction validation
- Edge cases (nested, multiple params, etc.)

### Example Tests

- `examples/basic_usage.rs` - Working demonstration

## Limitations & Future Work

### Current Limitations

1. HTTP method detection is basic (function name parsing)
2. No support for middleware per route
3. No catch-all routes (`[...slug]`)
4. No optional parameters (`[[optional]]`)

### Future Enhancements

1. **Method Annotations**
   ```rust
   #[method(POST)]
   pub async fn handler() -> impl IntoResponse { ... }
   ```

2. **Route Middleware**
   ```rust
   #[middleware(auth)]
   pub async fn handler() -> impl IntoResponse { ... }
   ```

3. **Catch-All Routes**
   ```
   [...]slug.rs → /*slug
   ```

4. **Optional Segments**
   ```
   [[optional]].rs → /:optional?
   ```

5. **API Groups**
   ```
   (api)/users.rs → /api/users (with grouping)
   ```

## Performance

- **Compile time**: O(n) where n = number of route files
- **Runtime**: Zero overhead (code generated at compile time)
- **Memory**: No runtime route table (compiled into binary)

## Dependencies

- `proc-macro2` - Token stream manipulation
- `quote` - Code generation
- `syn` - Rust code parsing (for future enhancements)

## File Structure

```
iron-macros/
├── src/
│   ├── lib.rs           # Main macro entry point
│   └── route_gen.rs     # Route discovery & codegen
├── tests/
│   └── unit_tests.rs    # Integration tests
├── examples/
│   └── basic_usage.rs   # Working example
├── Cargo.toml
├── README.md            # User documentation
└── IMPLEMENTATION.md    # This file
```

## Usage in Iron Framework

The macro integrates seamlessly with Iron:

```rust
use iron_macros::generate_routes;

#[tokio::main]
async fn main() {
    let app = generate_routes!();
    // app is an Axum Router ready to serve
}
```

## Debugging

To see generated code, use `cargo expand`:

```bash
cargo install cargo-expand
cargo expand --example basic_usage
```

This shows the exact code the macro generates.

## Contributing

When adding features:

1. Add tests in `route_gen.rs`
2. Update `generate_router_code()` for new syntax
3. Add integration test in `tests/`
4. Update documentation in `README.md`
5. Add example if needed

## References

- [Axum routing](https://docs.rs/axum/latest/axum/routing/)
- [Next.js file-based routing](https://nextjs.org/docs/routing/introduction)
- [Proc macro documentation](https://doc.rust-lang.org/reference/procedural-macros.html)
