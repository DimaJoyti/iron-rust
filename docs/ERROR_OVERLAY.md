# Iron Framework - Error Overlay System

Production-ready error overlay and live reload system for Iron framework, providing Next.js/Vite-style development experience.

## Features

### 🎨 Beautiful Error Overlays
- **Modern Design**: Dark theme with glass-morphism effects
- **Syntax Highlighting**: Code snippets with proper formatting
- **Mobile Responsive**: Works perfectly on all screen sizes
- **Accessibility**: Full ARIA support and keyboard navigation

### ⚡ Live Reload System
- **WebSocket Connection**: Real-time communication with development server
- **Auto-Reconnect**: Exponential backoff reconnection strategy
- **Build Status**: Visual indicator showing build state
- **Smooth Transitions**: Fade animations for seamless reloads

### 🔧 Developer Experience
- **Error Types**: Compilation errors, runtime panics, SQLx errors
- **Stack Traces**: Beautiful stack trace visualization
- **Code Context**: Shows 5 lines before/after error location
- **Keyboard Shortcuts**: ESC to close, R to reload

## Architecture

```
┌─────────────────────────────────────────────┐
│           Browser Client                     │
│  ┌────────────────────────────────────────┐ │
│  │  client.js (Enhanced LiveReload)       │ │
│  │  - WebSocket connection                │ │
│  │  - Build status indicator              │ │
│  │  - Error overlay display               │ │
│  └────────────────────────────────────────┘ │
└──────────────────┬──────────────────────────┘
                   │ WebSocket (ws://localhost:3001)
                   │
┌──────────────────▼──────────────────────────┐
│       Iron Development Server               │
│  ┌────────────────────────────────────────┐ │
│  │  LiveReloadServer (livereload.rs)      │ │
│  │  - WebSocket server                    │ │
│  │  - Broadcast messages                  │ │
│  └────────────────────────────────────────┘ │
│  ┌────────────────────────────────────────┐ │
│  │  InjectionMiddleware (inject.rs)       │ │
│  │  - HTML response interception          │ │
│  │  - Script injection                    │ │
│  │  - Error overlay injection             │ │
│  └────────────────────────────────────────┘ │
│  ┌────────────────────────────────────────┐ │
│  │  ErrorOverlay (error_overlay.rs)       │ │
│  │  - Parse compiler errors               │ │
│  │  - Generate HTML overlays              │ │
│  └────────────────────────────────────────┘ │
└─────────────────────────────────────────────┘
```

## Usage

### Basic Setup

```rust
use iron_core::hot_reload::{
    LiveReloadServer,
    InjectionConfig,
    create_injection_middleware,
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    // Create LiveReload server
    let livereload = Arc::new(LiveReloadServer::default()?);
    let livereload_clone = Arc::clone(&livereload);

    // Start LiveReload server in background
    tokio::spawn(async move {
        livereload_clone.start().await
    });

    // Create your Axum app with injection middleware
    let app = Router::new()
        .route("/", get(index_handler))
        .layer(axum::middleware::from_fn(
            create_injection_middleware(InjectionConfig::new())
        ));

    // Start web server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
```

### Error Handling

```rust
use iron_core::hot_reload::ErrorOverlay;

// Parse Rust compiler error
let rustc_output = r#"
error[E0425]: cannot find value `foo` in this scope
  --> src/app.rs:15:5
"#;

if let Some(overlay) = ErrorOverlay::from_rustc_error(rustc_output) {
    println!("Error: {}", overlay.message);
}

// Create manual error
let error = ErrorOverlay::new("Type Error", "Expected String, got i32")
    .with_location("src/main.rs".to_string(), 42, 10)
    .with_code("E0308".to_string())
    .with_snippet(code_snippet);

// Generate HTML for injection
let html = error.generate_html();
```

### Triggering Reloads

```rust
// Broadcast reload to all connected clients
livereload.broadcast_reload("file_changed", Some("src/app.rs".to_string()))?;

// Send custom message
livereload.sender().send(ReloadMessage::Reload {
    reason: "build_success".to_string(),
    path: Some("src/components/button.rs".to_string()),
})?;
```

## WebSocket Message Protocol

### Client → Server

```json
{
  "type": "pong"
}
```

### Server → Client

#### Reload Message
```json
{
  "type": "reload",
  "reason": "file_changed",
  "path": "src/app.rs"
}
```

#### Build Status Messages
```json
{
  "type": "building"
}

{
  "type": "buildsuccess"
}

{
  "type": "builderror",
  "error": "Compilation failed",
  "overlay": "<html>...</html>"
}
```

#### Connection Messages
```json
{
  "type": "connected",
  "client_id": "uuid-here"
}

{
  "type": "ping"
}
```

## Error Overlay Types

### Compilation Errors
- Rust compiler errors (`rustc`)
- Leptos macro errors
- SQLx compile-time query validation errors

### Runtime Errors
- Panic with stack traces
- Custom error messages

### Error Display
```
┌─────────────────────────────────────────────┐
│ ✖ Compilation Error                     [×] │
├─────────────────────────────────────────────┤
│                                             │
│ error[E0425]: cannot find value `foo`      │
│   --> src/app.rs:15:5                       │
│                                             │
│ 13 │ #[component]                            │
│ 14 │ pub fn Home() -> impl IntoView {        │
│ 15 │     foo                                 │
│    │     ^^^ not found in this scope        │
│ 16 │ }                                       │
│                                             │
│ [Copy Error] [Reload Page]                 │
└─────────────────────────────────────────────┘
```

## Build Status Indicator

Located bottom-right of screen:

```
┌──────────────┐
│ ● Building...│  (yellow, pulsing)
└──────────────┘

┌──────────────┐
│ ✓ Connected  │  (green, static)
└──────────────┘

┌──────────────┐
│ ✖ Error      │  (red, clickable)
└──────────────┘
```

## Keyboard Shortcuts

- **ESC**: Close error overlay
- **R**: Reload page (when overlay is open)
- **Ctrl/Cmd + Shift + R**: Force reload

## Styling

### CSS Variables
```css
--error-overlay-bg: #1a1a1a
--error-overlay-border: #333
--error-text: #e5e5e5
--error-code-bg: #0f0f0f
--error-accent: #dc2626
--success-color: #10b981
--warning-color: #fbbf24
```

### Responsive Breakpoints
- Mobile: < 768px (full screen overlay)
- Desktop: ≥ 768px (centered modal)

## Performance

- **Client Script**: ~8KB (minified)
- **CSS Styles**: ~6KB (minified)
- **WebSocket Overhead**: Minimal (<1KB/message)
- **Reconnection**: Exponential backoff (1s → 30s max)

## Examples

### Run Error Overlay Demo
```bash
cargo run --example error_overlay_demo
```

### Run Enhanced LiveReload Demo
```bash
cargo run --example enhanced_livereload_demo --features hot-reload
```

Then open http://localhost:3000 in your browser.

## Testing

```bash
# Run all hot reload tests
cargo test --features hot-reload

# Test error overlay parsing
cargo test error_overlay

# Test injection middleware
cargo test inject
```

## Integration with Build Tools

### Cargo Watch Integration
```bash
# Watch for file changes and trigger reload
cargo watch -x build -s 'echo "Build complete"'
```

### Custom Build Script
```rust
// In your build watcher
if build_succeeded {
    livereload.broadcast_reload("build_success", path)?;
} else {
    let overlay = ErrorOverlay::from_rustc_error(&build_output)?;
    let config = InjectionConfig::new().with_error(overlay);
    // Store config for next request
}
```

## Browser Compatibility

- Chrome/Edge: ✅ Full support
- Firefox: ✅ Full support
- Safari: ✅ Full support
- Mobile browsers: ✅ Full support

## Accessibility Features

- **ARIA Labels**: All interactive elements labeled
- **Keyboard Navigation**: Full keyboard support
- **Screen Reader**: Proper semantic HTML
- **Focus Management**: Logical focus order
- **High Contrast**: WCAG AAA compliant

## Security Considerations

- **Development Only**: Never enable in production
- **Localhost Binding**: WebSocket server binds to 127.0.0.1
- **HTML Escaping**: All error messages properly escaped
- **No XSS**: Safe HTML generation

## Future Enhancements

- [ ] Hot Module Replacement (HMR)
- [ ] Source map support
- [ ] Error grouping
- [ ] Performance metrics
- [ ] Custom themes
- [ ] Error history
- [ ] Screenshot on error

## Troubleshooting

### WebSocket Connection Failed
- Check LiveReload server is running on port 3001
- Verify firewall allows localhost connections
- Check browser console for errors

### Error Overlay Not Showing
- Ensure InjectionConfig has error set
- Verify HTML has `</body>` tag for injection
- Check injection middleware is registered

### Styles Not Loading
- Verify styles.css is included in binary
- Check Content-Security-Policy headers
- Inspect browser console for CSS errors

## License

MIT License - See LICENSE file for details
