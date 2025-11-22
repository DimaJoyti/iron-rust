# Hot Reload Module

Browser auto-reload system for Iron framework development.

## Components

### LiveReload Server (`livereload.rs`)
- WebSocket server on port 3001
- Client connection management
- Broadcast reload messages
- Health monitoring (ping/pong)
- Graceful shutdown

### LiveReload Client (`livereload.js`)
- Auto-reconnect with exponential backoff
- Full page reload on file changes
- Connection health monitoring
- Console logging for debugging
- <100 lines of vanilla JavaScript

### File Watcher Integration
Works seamlessly with the file watcher in this module:

```rust
use iron_core::hot_reload::{FileWatcherBuilder, LiveReloadServer};
use std::sync::Arc;
use std::time::Duration;

let livereload = Arc::new(LiveReloadServer::default()?);
let watcher = FileWatcherBuilder::new("./src")
    .watch_patterns(&["*.rs"])
    .build()?;

// Watch and broadcast
loop {
    if let Ok(event) = watcher.recv_timeout(Duration::from_secs(1)) {
        let path = event.path().display().to_string();
        livereload.broadcast_reload("file_changed", Some(path))?;
    }
}
```

## Usage

### Feature Flag

```toml
[dependencies]
iron-core = { version = "0.1", features = ["hot-reload"] }
```

### Quick Start

```rust
use iron_core::hot_reload::LiveReloadServer;
use std::sync::Arc;

let server = Arc::new(LiveReloadServer::default()?);
let server_clone = Arc::clone(&server);

// Start server
tokio::spawn(async move {
    server_clone.start().await
});

// Broadcast reload
server.broadcast_reload("file_changed", Some("src/app.rs".to_string()))?;
```

### SSR Integration

The LiveReload script is automatically injected into HTML in development mode:

```rust
// In render.rs
#[cfg(feature = "hot-reload")]
fn render_livereload_script() -> String {
    use crate::hot_reload::LIVERELOAD_SCRIPT;
    format!(r#"<script>{}</script>"#, LIVERELOAD_SCRIPT)
}

#[cfg(not(feature = "hot-reload"))]
fn render_livereload_script() -> String {
    String::new() // No script in production
}
```

## Protocol

WebSocket messages (JSON):

```json
// Server → Client: Reload request
{
  "type": "reload",
  "reason": "file_changed",
  "path": "src/app.rs"
}

// Server → Client: Ping
{
  "type": "ping"
}

// Client → Server: Pong
{
  "type": "pong"
}

// Server → Client: Connection established
{
  "type": "connected",
  "client_id": "uuid-here"
}
```

## Configuration

### Constants

```rust
pub const DEFAULT_LIVERELOAD_PORT: u16 = 3001;
const CLIENT_TIMEOUT: Duration = Duration::from_secs(30);
const PING_INTERVAL: Duration = Duration::from_secs(15);
const BROADCAST_CAPACITY: usize = 100;
```

### Custom Port

```rust
let server = LiveReloadServer::new(3002)?;
```

## Testing

Run with feature flag:

```bash
cargo test --features hot-reload --test hot_reload
```

Example demo:

```bash
cargo run --example livereload_demo --features hot-reload
```

## Architecture

```
┌─────────────────┐         ┌──────────────────┐
│  File Watcher   │────────▶│ LiveReload Server│
│   (notify)      │  event  │   (WebSocket)    │
└─────────────────┘         └──────────────────┘
                                      │
                                      │ broadcast
                                      ▼
                            ┌──────────────────┐
                            │  Browser Clients │
                            │   (WebSocket)    │
                            └──────────────────┘
                                      │
                                      │ reload
                                      ▼
                            ┌──────────────────┐
                            │   Page Refresh   │
                            └──────────────────┘
```

## Files

- `livereload.rs` - WebSocket server implementation
- `livereload.js` - Browser client script
- `mod.rs` - Module exports and documentation
- `README.md` - This file

## See Also

- [LIVERELOAD.md](../../LIVERELOAD.md) - Complete documentation
- [livereload_demo.rs](../../examples/livereload_demo.rs) - Working example
- [File Watcher](./watcher.rs) - File system monitoring
