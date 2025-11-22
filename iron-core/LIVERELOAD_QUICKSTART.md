# LiveReload Quick Start

Browser auto-reload in 3 steps.

## 1. Enable Feature

```toml
[dependencies]
iron-core = { version = "0.1", features = ["hot-reload"] }
```

## 2. Start Server

```rust
use iron_core::hot_reload::LiveReloadServer;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let livereload = Arc::new(LiveReloadServer::default()?);
    let server_clone = Arc::clone(&livereload);

    tokio::spawn(async move {
        server_clone.start().await
    });

    // Your app...
    Ok(())
}
```

## 3. Watch & Broadcast

```rust
use iron_core::hot_reload::FileWatcherBuilder;
use std::time::Duration;

let watcher = FileWatcherBuilder::new("./src")
    .watch_patterns(&["*.rs"])
    .build()?;

let reload = livereload.clone();
tokio::spawn(async move {
    loop {
        if let Ok(event) = watcher.recv_timeout(Duration::from_secs(1)) {
            let path = event.path().display().to_string();
            let _ = reload.broadcast_reload("file_changed", Some(path));
        }
    }
});
```

## SSR (Automatic)

Script auto-injected in development:

```rust
use iron_core::ssr::render_to_string;

let html = render_to_string(
    leptos_options,
    || view! { <App /> },
    "/",
).await?;
// LiveReload script included automatically
```

## Test It

```bash
# Run demo
cargo run --example livereload_demo --features hot-reload

# Run tests
cargo test --features hot-reload --test hot_reload
```

## Client (Browser)

WebSocket connects to `ws://localhost:3001` automatically.

Console output:
```
🔄 [LiveReload] Initializing LiveReload client
🔄 [LiveReload] Connected to server
🔄 [LiveReload] Reloading: src/app.rs (file_changed)
```

## Configuration

### Custom Port

```rust
let server = LiveReloadServer::new(3002)?;
```

### File Patterns

```rust
let watcher = FileWatcherBuilder::new("./src")
    .watch_patterns(&["*.rs", "*.toml", "*.css"])
    .ignore_patterns(&["target", ".git"])
    .debounce_duration(Duration::from_millis(100))
    .build()?;
```

## Production

Auto-disabled without feature:

```bash
cargo build --release
# No hot-reload (feature not in defaults)
```

## Docs

- [LIVERELOAD.md](./LIVERELOAD.md) - Complete guide
- [examples/livereload_demo.rs](./examples/livereload_demo.rs) - Working demo
- [src/hot_reload/README.md](./src/hot_reload/README.md) - Module docs

## Troubleshooting

**No reload?** Check browser console:
```
🔄 [LiveReload] Connected to server
```

**Port in use?** Change port:
```rust
LiveReloadServer::new(3002)
```

**Not working?** Enable feature:
```toml
features = ["hot-reload"]
```
