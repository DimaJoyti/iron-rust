# Iron Macros

Procedural macros for the Iron web framework, providing compile-time file-based routing similar to Next.js.

## Features

- **File-based routing**: Automatically generate Axum routes from your filesystem structure
- **Dynamic parameters**: Support for `[param]` syntax in filenames
- **Compile-time validation**: Route conflicts detected at build time
- **Zero runtime overhead**: All route discovery happens during compilation
- **Type-safe**: Leverages Rust's type system for safe route handling

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
iron-macros = "0.1"
axum = "0.7"
```

## Usage

### Basic Setup

1. Create a `src/routes` directory in your project
2. Add route handler files following the naming conventions
3. Use the `generate_routes!()` macro to create your router

### File Naming Conventions

| File Path | Generated Route | Description |
|-----------|----------------|-------------|
| `index.rs` | `/` | Root route |
| `about.rs` | `/about` | Static route |
| `[id].rs` | `/:id` | Dynamic parameter |
| `users/[id].rs` | `/users/:id` | Nested dynamic |
| `blog/[slug].rs` | `/blog/:slug` | Nested with param |

### Example Project Structure

```
src/
├── main.rs
└── routes/
    ├── index.rs           → GET /
    ├── about.rs           → GET /about
    ├── users/
    │   ├── index.rs       → GET /users
    │   └── [id].rs        → GET /users/:id
    └── blog/
        ├── index.rs       → GET /blog
        └── [slug].rs      → GET /blog/:slug
```

### Route Handler Files

Each route file must export a `handler` function:

**src/routes/index.rs:**
```rust
use axum::{response::IntoResponse, http::StatusCode};

pub async fn handler() -> impl IntoResponse {
    (StatusCode::OK, "Home page")
}
```

**src/routes/users/[id].rs:**
```rust
use axum::{response::IntoResponse, http::StatusCode, extract::Path};

pub async fn handler(Path(id): Path<String>) -> impl IntoResponse {
    (StatusCode::OK, format!("User: {}", id))
}
```

### Main Application

**src/main.rs:**
```rust
use iron_macros::generate_routes;
use axum::Router;

#[tokio::main]
async fn main() {
    // Generate router from src/routes directory
    let app = generate_routes!();

    // Or specify custom routes directory
    // let app = generate_routes!("src/api");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
```

## HTTP Methods

By default, routes use GET method. To specify different methods, name your handler function:

```rust
// GET (default)
pub async fn handler() -> impl IntoResponse { ... }

// POST
pub async fn post() -> impl IntoResponse { ... }

// PUT
pub async fn put() -> impl IntoResponse { ... }

// DELETE
pub async fn delete() -> impl IntoResponse { ... }

// PATCH
pub async fn patch() -> impl IntoResponse { ... }
```

## Advanced Features

### Multiple Parameters

**src/routes/shop/[category]/[id].rs:**
```rust
use axum::{response::IntoResponse, extract::Path};

pub async fn handler(Path((category, id)): Path<(String, String)>) -> impl IntoResponse {
    format!("Category: {}, Product: {}", category, id)
}
```

Generated route: `/shop/:category/:id`

### Custom Routes Path

```rust
// Generate routes from custom directory
let app = generate_routes!("src/api");
```

### Route Validation

The macro performs compile-time validation:

- **Duplicate routes**: Detects multiple handlers for same path+method
- **Invalid paths**: Ensures valid Rust module structure
- **Missing directory**: Clear error if routes directory doesn't exist

## Error Handling

### Compilation Errors

If route conflicts exist, you'll get a clear compile error:

```
error: Route validation failed: Route conflict: GET /users/:id is defined multiple times
```

### Runtime Behavior

- Routes are generated at compile time
- No filesystem access at runtime
- Zero runtime overhead for route discovery

## Implementation Details

### Generated Code

The `generate_routes!()` macro expands to:

```rust
{
    use axum::Router;
    Router::new()
        .route("/", axum::routing::get(routes::index::handler))
        .route("/about", axum::routing::get(routes::about::handler))
        .route("/users/:id", axum::routing::get(routes::users::id::handler))
        // ... more routes
}
```

### Module Path Mapping

File paths are converted to Rust module paths:

- `[param]` → `param` (brackets removed)
- `user-profile` → `user_profile` (hyphens to underscores)
- `nested/path` → `nested::path` (directories become modules)

### Dynamic Parameter Extraction

Files with `[param]` syntax:

1. Generate Axum routes with `:param` syntax
2. Map to module without brackets: `[id].rs` → `id` module
3. Handler receives `Path` extractor with parameter

## Examples

See the `examples/` directory for complete working examples:

```bash
cargo run --example basic_usage -p iron-macros
```

## Development

### Running Tests

```bash
cargo test -p iron-macros
```

### Building

```bash
cargo build -p iron-macros
```

## License

MIT OR Apache-2.0

## Contributing

Contributions welcome! Please ensure:

- All tests pass
- Code is formatted with `rustfmt`
- New features include tests and documentation
