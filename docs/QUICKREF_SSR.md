# Iron SSR Quick Reference

## Files Created

```
iron-core/src/ssr/
├── mod.rs           - Module exports
├── config.rs        - SSR configuration (SsrConfig, SsrMode)
├── render.rs        - Rendering utilities (render_to_string, render_error)
├── handler.rs       - Axum handlers (leptos_routes_handler, static_handler)
├── state.rs         - Server state (SsrState)
├── hydration.rs     - Client hydration utilities (created by user)
└── README.md        - Documentation

iron-core/examples/leptos_ssr.rs  - Complete SSR example (433 lines)
SSR_IMPLEMENTATION.md              - Implementation summary
QUICKREF_SSR.md                    - This file
```

## Basic Usage

```rust
use iron_core::ssr::{SsrConfig, SsrState, create_ssr_router};
use leptos::*;

#[component]
fn App() -> impl IntoView {
    view! { <div>"Hello Iron!"</div> }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = SsrConfig::development();
    let state = SsrState::new(config);
    let app = create_ssr_router(state, App);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

## With Database

```rust
use iron_core::db::{create_pool, DbConfig};
use iron_core::ssr::{SsrConfig, SsrState, create_ssr_router};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Setup DB
    let db_config = DbConfig { /* ... */ };
    let pool = create_pool(&db_config).await?;

    // Setup SSR with DB
    let config = SsrConfig::development();
    let state = SsrState::with_db(config, pool);
    let app = create_ssr_router(state, App);

    // Serve
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

## Configuration

```rust
// Development
let config = SsrConfig::development();

// Production
let config = SsrConfig::production();

// Custom
let config = SsrConfig {
    site_root: "dist".to_string(),
    site_pkg_dir: "assets".to_string(),
    reload_port: 3001,
    mode: SsrMode::Ssr,
    hash_router: false,
    env: "dev".to_string(),
};
```

## Key Types

```rust
// Configuration
pub struct SsrConfig { /* ... */ }
pub enum SsrMode { Ssr, Csr, Ssg }

// State
pub struct SsrState {
    pub leptos_options: LeptosOptions,
    pub ssr_config: SsrConfig,
    pub db_pool: Option<Arc<Pool>>,
}

// Rendering
pub struct RenderResult {
    pub html: String,
    pub status: u16,
    pub headers: Vec<(String, String)>,
}
```

## Public API

```rust
// From config.rs
pub use config::{SsrConfig, SsrMode};

// From handler.rs
pub use handler::{
    create_ssr_router,
    leptos_routes_handler,
    static_handler,
};

// From render.rs
pub use render::{
    render_to_string,
    render_to_stream,
    render_error,
    RenderResult,
};

// From state.rs
pub use state::SsrState;
```

## Run Example

```bash
# Without database
cargo run --example leptos_ssr

# With database
DATABASE_URL=postgres://localhost/mydb cargo run --example leptos_ssr
```

## Testing

```bash
# Run SSR tests
cargo test --package iron-core --lib ssr

# Check compilation
cargo check --package iron-core
```

## Directory Structure

```
target/site/           # SSR output directory
└── pkg/              # WASM/JS assets
    ├── iron-app.js
    ├── iron-app_bg.wasm
    └── style.css
```

## Key Features

- ✅ Server-side rendering with hydration
- ✅ Static file serving (WASM/JS/CSS)
- ✅ Development & production modes
- ✅ Optional database integration
- ✅ Type-safe components
- ✅ Error boundaries
- ✅ Streaming SSR foundation
- ✅ Hot reload support (WebSocket skeleton)

## Next Steps

1. Fix server_fn module compilation (separate issue)
2. Test SSR independently
3. Implement full streaming SSR
4. Add production build pipeline
5. Create more examples

## Resources

- `/home/dima/Desktop/FUN/iron-rust/iron-core/src/ssr/README.md` - Full documentation
- `/home/dima/Desktop/FUN/iron-rust/SSR_IMPLEMENTATION.md` - Implementation details
- `/home/dima/Desktop/FUN/iron-rust/iron-core/examples/leptos_ssr.rs` - Complete example
