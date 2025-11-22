# Iron SSR Module

Server-Side Rendering infrastructure for Leptos integration in the Iron framework.

## Overview

The SSR module provides Next.js-like server-side rendering capabilities with:
- Server-side rendering with hydration
- Streaming SSR support
- Static asset serving (JS/WASM/CSS)
- Development hot reload
- Type-safe component props
- Database integration

## Architecture

```
ssr/
├── mod.rs          - Module exports
├── config.rs       - SSR configuration
├── render.rs       - Rendering utilities
├── handler.rs      - Axum HTTP handlers
└── state.rs        - Server state management
```

## Usage

### Basic Setup

```rust
use iron_core::ssr::{SsrConfig, SsrState, create_ssr_router};
use leptos::*;

#[component]
fn App() -> impl IntoView {
    view! {
        <div>"Hello from Iron!"</div>
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configure SSR
    let config = SsrConfig::development();
    let state = SsrState::new(config);

    // Create router
    let app = create_ssr_router(state, App);

    // Start server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
```

### With Database

```rust
use iron_core::db::{create_pool, DbConfig};
use iron_core::ssr::{SsrConfig, SsrState, create_ssr_router};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup database
    let db_config = DbConfig {
        url: "postgres://localhost/mydb".to_string(),
        max_connections: Some(10),
        ..Default::default()
    };
    let pool = create_pool(&db_config).await?;

    // Configure SSR with database
    let ssr_config = SsrConfig::development();
    let state = SsrState::with_db(ssr_config, pool);

    // Create router
    let app = create_ssr_router(state, App);

    // Start server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
```

## Configuration

### SsrConfig

```rust
pub struct SsrConfig {
    pub site_root: String,      // "target/site"
    pub site_pkg_dir: String,   // "pkg"
    pub reload_port: u16,       // 3001
    pub mode: SsrMode,          // Ssr/Csr/Ssg
    pub hash_router: bool,      // false
    pub env: String,            // "dev" or "prod"
}
```

### Development vs Production

```rust
// Development mode
let config = SsrConfig::development();
// - Hot reload enabled
// - Dev server on port 3001
// - Source maps included

// Production mode
let config = SsrConfig::production();
// - Hot reload disabled
// - Optimized builds
// - No source maps
```

## Components

### Rendering System (`render.rs`)

- `render_to_string()` - Complete SSR rendering
- `render_to_stream()` - Streaming SSR (for large pages)
- `render_error()` - Error boundary fallback
- Automatic hydration script injection
- Asset path resolution

### HTTP Handlers (`handler.rs`)

- `leptos_routes_handler` - SSR route rendering
- `static_handler` - Static file serving
- `create_ssr_router` - Complete router setup
- Proper MIME types for WASM/JS
- Error handling

### Server State (`state.rs`)

```rust
pub struct SsrState {
    pub leptos_options: LeptosOptions,
    pub ssr_config: SsrConfig,
    pub db_pool: Option<Arc<Pool>>,
}
```

Shared across all SSR requests:
- Leptos configuration
- Optional database pool
- Development settings

## Examples

See `iron-core/examples/leptos_ssr.rs` for a complete example featuring:
- Multiple pages with routing
- Interactive components
- Server functions
- Database integration
- Responsive design

Run with:
```bash
cargo run --example leptos_ssr
```

## Features

### Server-Side Rendering
- Fast initial page loads
- SEO-friendly HTML
- Progressive enhancement

### Hydration
- Client-side interactivity
- Automatic WASM loading
- State preservation

### Static Assets
- Automatic serving of JS/WASM/CSS
- Proper MIME types
- Path resolution

### Development
- Hot reload support
- Clear error messages
- Fast iteration

## Integration

### With File-Based Routing

```rust
use iron_core::router::Router;
use iron_core::ssr::{create_ssr_router, SsrState};

// File-based routes work seamlessly with SSR
let router = Router::new()
    .nest_service("/", create_ssr_router(state, App));
```

### With Axum Middleware

```rust
use tower_http::cors::CorsLayer;

let app = create_ssr_router(state, App)
    .layer(CorsLayer::permissive());
```

## Best Practices

1. **State Management**: Use `SsrState` for shared data
2. **Error Handling**: Implement error boundaries in components
3. **Performance**: Use streaming SSR for large pages
4. **Security**: Validate all user inputs in server functions
5. **Development**: Use dev mode for fast iteration

## Next Steps

- Add server function support
- Implement proper error boundaries
- Add streaming SSR implementation
- Setup hot reload WebSocket
- Create production build pipeline

## References

- [Leptos Documentation](https://leptos-rs.github.io/leptos/)
- [Axum Documentation](https://docs.rs/axum/)
- [Iron Framework](https://github.com/yourusername/iron)
