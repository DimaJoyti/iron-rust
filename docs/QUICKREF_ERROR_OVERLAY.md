# Error Overlay - Quick Reference

Quick reference for using Iron's error overlay and live reload system.

## Setup (5 minutes)

```rust
use iron_core::hot_reload::{
    LiveReloadServer, InjectionConfig,
    create_injection_middleware,
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    // 1. Start LiveReload server
    let livereload = Arc::new(LiveReloadServer::default()?);
    let lr_clone = Arc::clone(&livereload);

    tokio::spawn(async move {
        lr_clone.start().await
    });

    // 2. Add middleware to your Axum app
    let app = Router::new()
        .route("/", get(handler))
        .layer(axum::middleware::from_fn(
            create_injection_middleware(InjectionConfig::new())
        ));

    // 3. Run server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

## Error Handling

### Parse Compiler Error
```rust
use iron_core::hot_reload::ErrorOverlay;

let output = "error[E0425]: cannot find value `foo`...";
if let Some(overlay) = ErrorOverlay::from_rustc_error(output) {
    // Use overlay
}
```

### Create Manual Error
```rust
let error = ErrorOverlay::new("Build Error", "Failed to compile")
    .with_location("src/main.rs".to_string(), 42, 10)
    .with_code("E0308".to_string())
    .with_snippet(code_context);
```

### Inject Error in Response
```rust
let config = InjectionConfig::new()
    .with_error(overlay);
// Middleware will inject automatically
```

## Trigger Reload

```rust
// Simple reload
livereload.broadcast_reload("file_changed", Some("src/app.rs".to_string()))?;

// Build success (triggers reload)
livereload.sender().send(ReloadMessage::Reload {
    reason: "build_success".to_string(),
    path: Some(file_path),
})?;
```

## Message Types

```rust
use iron_core::hot_reload::ReloadMessage;

// Building status
ReloadMessage::Reload {
    reason: "building".to_string(),
    path: None
}

// Build success (client will reload)
ReloadMessage::Reload {
    reason: "build_success".to_string(),
    path: Some("src/app.rs".to_string())
}

// Ping (keep-alive)
ReloadMessage::Ping
```

## Client-Side

The client script is auto-injected via middleware.

### Manual Script Injection
```rust
let client_script = iron_core::hot_reload::CLIENT_SCRIPT;
// Inject before </body>
html.replace("</body>", &format!("<script>{}</script></body>", client_script))
```

## Testing

```bash
# Run tests
cargo test error_overlay
cargo test inject

# Run demo
cargo run --example error_overlay_demo
cargo run --example enhanced_livereload_demo --features hot-reload
```

## Keyboard Shortcuts

- **ESC** - Close error overlay
- **R** - Reload page (when overlay open)
- **Ctrl/Cmd+Shift+R** - Force reload

## WebSocket Protocol

Connect to `ws://localhost:3001`

**Server → Client:**
```json
{"type": "reload", "reason": "file_changed", "path": "src/app.rs"}
{"type": "building"}
{"type": "buildsuccess"}
{"type": "builderror", "error": "...", "overlay": "<html>..."}
{"type": "ping"}
{"type": "connected", "client_id": "..."}
```

**Client → Server:**
```json
{"type": "pong"}
```

## Customization

### Custom Scripts
```rust
let config = InjectionConfig::new()
    .add_script("console.log('Custom init');".to_string());
```

### Disable Injection
```rust
let config = InjectionConfig::new()
    .enabled(false); // For production
```

## Integration with File Watcher

```rust
use iron_core::hot_reload::FileWatcherBuilder;

let watcher = FileWatcherBuilder::new("./src")
    .watch_patterns(&["*.rs"])
    .build()?;

for event in watcher.events() {
    if event.is_modified() {
        // Trigger rebuild
        // On success: livereload.broadcast_reload(...)
        // On error: create ErrorOverlay and inject
    }
}
```

## Common Patterns

### Development Server
```rust
// Development mode with hot reload
if cfg!(debug_assertions) {
    let config = InjectionConfig::new();
    app.layer(axum::middleware::from_fn(
        create_injection_middleware(config)
    ))
} else {
    app // No injection in production
}
```

### Error Handling in Build
```rust
match build_result {
    Ok(_) => {
        livereload.broadcast_reload("build_success", Some(file))?;
    }
    Err(output) => {
        if let Some(overlay) = ErrorOverlay::from_rustc_error(&output) {
            // Store overlay for next request
            app_state.set_error(overlay);
        }
    }
}
```

## Troubleshooting

### WebSocket Not Connecting
- Check port 3001 is free
- Verify LiveReload server is running
- Check browser console for errors

### Error Overlay Not Showing
- Ensure InjectionConfig has error set
- Verify HTML has `</body>` tag
- Check middleware is registered

### Styles Not Loading
- Verify styles.css is included in binary
- Check browser console for CSS errors
- Inspect Network tab for 404s

## Performance

- Client script: ~8KB (minified)
- CSS: ~6KB (minified)
- WebSocket messages: <1KB each
- Minimal overhead in development

## Examples

See:
- `examples/error_overlay_demo.rs` - Error parsing
- `examples/enhanced_livereload_demo.rs` - Full server

## API Reference

**ErrorOverlay:**
```rust
ErrorOverlay::new(title, message)
    .with_location(file, line, col)
    .with_code(error_code)
    .with_snippet(code)
    .add_frame(StackFrame::new(fn_name))
    .generate_html()
```

**InjectionConfig:**
```rust
InjectionConfig::new()
    .enabled(bool)
    .with_error(overlay)
    .add_script(js_code)
```

**LiveReloadServer:**
```rust
LiveReloadServer::new(port)
    .start() // Start server
    .broadcast_reload(reason, path) // Send reload
    .sender() // Get broadcast sender
    .client_count() // Connected clients
```

## More Info

Full docs: `docs/ERROR_OVERLAY.md`
