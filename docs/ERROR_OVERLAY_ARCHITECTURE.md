# Error Overlay System Architecture

Visual architecture guide for Iron's error overlay and live reload system.

## System Overview

```
┌──────────────────────────────────────────────────────────────────┐
│                         Browser Client                            │
│                                                                   │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │              HTML Page with Injected Scripts             │    │
│  │                                                           │    │
│  │  ┌──────────────────────────────────────────────────┐   │    │
│  │  │  client.js (Enhanced LiveReload Client)          │   │    │
│  │  │  • WebSocket connection management               │   │    │
│  │  │  • Message handling (reload, error, status)      │   │    │
│  │  │  • Auto-reconnect with backoff                   │   │    │
│  │  │  • UI state management                           │   │    │
│  │  └──────────────────────────────────────────────────┘   │    │
│  │                                                           │    │
│  │  ┌──────────────────────────────────────────────────┐   │    │
│  │  │  Error Overlay UI (injected HTML)                │   │    │
│  │  │  • Modal with error details                      │   │    │
│  │  │  • Code snippet with highlighting                │   │    │
│  │  │  • Stack trace visualization                     │   │    │
│  │  │  • Action buttons (reload, copy)                 │   │    │
│  │  └──────────────────────────────────────────────────┘   │    │
│  │                                                           │    │
│  │  ┌──────────────────────────────────────────────────┐   │    │
│  │  │  Build Status Badge (bottom-right)               │   │    │
│  │  │  • Building (yellow, animated)                   │   │    │
│  │  │  • Success (green, static)                       │   │    │
│  │  │  • Error (red, clickable)                        │   │    │
│  │  └──────────────────────────────────────────────────┘   │    │
│  └─────────────────────────────────────────────────────────┘    │
└───────────────────────────┬──────────────────────────────────────┘
                            │
                            │ WebSocket (ws://localhost:3001)
                            │ JSON Messages
                            │
┌───────────────────────────▼──────────────────────────────────────┐
│                    Iron Development Server                        │
│                                                                   │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │              LiveReload WebSocket Server                 │    │
│  │              (livereload.rs)                             │    │
│  │                                                           │    │
│  │  • Accept WebSocket connections                          │    │
│  │  • Manage client registry                                │    │
│  │  • Broadcast messages to all clients                     │    │
│  │  • Handle ping/pong for connection health                │    │
│  └─────────────────────────────────────────────────────────┘    │
│                            ▲                                      │
│                            │                                      │
│  ┌─────────────────────────┴───────────────────────────────┐    │
│  │              Axum HTTP Server                            │    │
│  │                                                           │    │
│  │  ┌────────────────────────────────────────────────────┐ │    │
│  │  │  Injection Middleware (inject.rs)                  │ │    │
│  │  │  • Intercept HTML responses                        │ │    │
│  │  │  • Inject client.js before </body>                 │ │    │
│  │  │  • Inject error overlay HTML if present            │ │    │
│  │  │  • Update content-length header                    │ │    │
│  │  └────────────────────────────────────────────────────┘ │    │
│  │                                                           │    │
│  │  ┌────────────────────────────────────────────────────┐ │    │
│  │  │  Route Handlers                                    │ │    │
│  │  │  • Process requests                                │ │    │
│  │  │  • Generate HTML responses                         │ │    │
│  │  │  • Pass to middleware for injection                │ │    │
│  │  └────────────────────────────────────────────────────┘ │    │
│  └─────────────────────────────────────────────────────────┘    │
│                            ▲                                      │
│                            │                                      │
│  ┌─────────────────────────┴───────────────────────────────┐    │
│  │              Build System Integration                    │    │
│  │                                                           │    │
│  │  ┌────────────────────────────────────────────────────┐ │    │
│  │  │  File Watcher (watcher.rs)                         │ │    │
│  │  │  • Monitor src/ for changes                        │ │    │
│  │  │  • Trigger rebuild on modifications                │ │    │
│  │  │  • Debounce rapid changes                          │ │    │
│  │  └────────────────────────────────────────────────────┘ │    │
│  │                            │                              │    │
│  │  ┌────────────────────────▼────────────────────────────┐ │    │
│  │  │  Build Process                                      │ │    │
│  │  │  • Run cargo build                                  │ │    │
│  │  │  • Capture compiler output                          │ │    │
│  │  │  • Parse errors/warnings                            │ │    │
│  │  └────────────────────────────────────────────────────┘ │    │
│  │                            │                              │    │
│  │  ┌────────────────────────▼────────────────────────────┐ │    │
│  │  │  Error Handling (error_overlay.rs)                  │ │    │
│  │  │                                                      │ │    │
│  │  │  • Parse rustc error output                         │ │    │
│  │  │  • Extract error code, location, message            │ │    │
│  │  │  • Generate HTML overlay with styles                │ │    │
│  │  │  • Store in InjectionConfig                         │ │    │
│  │  └────────────────────────────────────────────────────┘ │    │
│  └─────────────────────────────────────────────────────────┘    │
└───────────────────────────────────────────────────────────────────┘
```

## Message Flow

### Successful Build Flow

```
File Change → Watcher Detects → Trigger Build
                                      │
                                      ▼
                              Build Succeeds
                                      │
                                      ▼
                    LiveReload.broadcast_reload("build_success")
                                      │
                                      ▼
                    WebSocket sends to all clients
                                      │
                                      ▼
                    Client receives message
                                      │
                                      ▼
                    Update status badge (green)
                                      │
                                      ▼
                    Smooth fade transition
                                      │
                                      ▼
                    window.location.reload()
```

### Build Error Flow

```
File Change → Watcher Detects → Trigger Build
                                      │
                                      ▼
                              Build Fails
                                      │
                                      ▼
                    Capture rustc error output
                                      │
                                      ▼
            ErrorOverlay::from_rustc_error(output)
                                      │
                                      ▼
                    Parse error details:
                    • Error code (E0425)
                    • File location (src/app.rs:15:5)
                    • Error message
                    • Code context
                                      │
                                      ▼
                    Generate HTML overlay
                                      │
                                      ▼
            Store in InjectionConfig.error_overlay
                                      │
                                      ▼
            Next HTTP request for HTML page
                                      │
                                      ▼
            Injection middleware intercepts
                                      │
                                      ▼
            Inject overlay HTML + client.js
                                      │
                                      ▼
            Client displays error overlay
                                      │
                                      ▼
            Update status badge (red, clickable)
```

## Component Interaction

```
┌─────────────────┐
│  ErrorOverlay   │
│  (error_overlay.rs)
│                 │
│  • Parse errors │
│  • Generate HTML│
│  • Escape text  │
└────────┬────────┘
         │
         │ provides HTML
         │
         ▼
┌─────────────────┐       inject       ┌──────────────┐
│ InjectionConfig │──────────────────▶ │   Axum       │
│  (inject.rs)    │                    │  Middleware  │
│                 │                    │              │
│  • Store overlay│                    │  • Intercept │
│  • Store scripts│                    │  • Inject    │
└─────────────────┘                    └──────────────┘
                                              │
                                              │ sends HTML
                                              ▼
                                       ┌──────────────┐
                                       │   Browser    │
                                       │              │
                                       │  client.js   │
                                       │  executes    │
                                       └──────────────┘
                                              │
                                              │ WebSocket
                                              ▼
                                       ┌──────────────┐
                                       │ LiveReload   │
                                       │   Server     │
                                       │              │
                                       │  • Broadcast │
                                       │  • Manage    │
                                       └──────────────┘
```

## Data Structures

### ErrorOverlay
```rust
pub struct ErrorOverlay {
    pub title: String,           // "Compilation Error"
    pub message: String,          // Error description
    pub file: Option<String>,     // "src/app.rs"
    pub line: Option<u32>,        // 15
    pub column: Option<u32>,      // 5
    pub code_snippet: Option<String>,  // Code context
    pub stack_trace: Vec<StackFrame>,  // Call stack
    pub error_code: Option<String>,    // "E0425"
}
```

### StackFrame
```rust
pub struct StackFrame {
    pub function: String,         // "app::main"
    pub file: Option<String>,     // "src/main.rs"
    pub line: Option<u32>,        // 42
    pub column: Option<u32>,      // 10
}
```

### InjectionConfig
```rust
pub struct InjectionConfig {
    pub enabled: bool,                      // Enable injection
    pub error_overlay: Option<ErrorOverlay>, // Error to show
    pub custom_scripts: Vec<String>,        // Extra JS
}
```

## WebSocket Protocol

### Message Types (Server → Client)

```javascript
// Reload request
{
  "type": "reload",
  "reason": "file_changed" | "build_success" | "manual",
  "path": "src/app.rs"  // optional
}

// Build status
{
  "type": "building"
}

{
  "type": "buildsuccess"
}

{
  "type": "builderror",
  "error": "Error message",
  "overlay": "<html>...</html>"  // optional
}

// Connection health
{
  "type": "ping"
}

{
  "type": "connected",
  "client_id": "uuid-v4-string"
}

// Future: Hot Module Update
{
  "type": "hotupdate",
  "module": "src/components/Button.rs"
}
```

### Message Types (Client → Server)

```javascript
// Health check response
{
  "type": "pong"
}
```

## State Management

### Client State
```javascript
// Connection state
ws: WebSocket | null
isReloading: boolean
reconnectDelay: number (1000 → 30000)

// UI state
buildStatus: 'building' | 'success' | 'error' | 'connected'
errorOverlay: string | null  // HTML content
```

### Server State
```rust
// LiveReload server
clients: HashMap<ClientId, ClientInfo>
broadcast_channel: Sender<ReloadMessage>
shutdown_signal: bool

// Injection middleware
current_error: Option<ErrorOverlay>
config: InjectionConfig
```

## Lifecycle

### Application Startup
```
1. Create LiveReloadServer on port 3001
2. Start WebSocket server in background task
3. Create Axum app with routes
4. Add injection middleware to app
5. Start HTTP server on port 3000
6. Start file watcher for src/
```

### Client Connection
```
1. Browser loads page
2. Injected client.js executes
3. WebSocket connects to ws://localhost:3001
4. Server sends "connected" message with client_id
5. Client displays status badge (green "Connected")
6. Ping/pong every 15 seconds for health check
```

### File Change → Reload
```
1. Developer modifies src/app.rs
2. File watcher detects change
3. Trigger cargo build
4. Build succeeds
5. Broadcast "buildsuccess" message
6. All connected clients receive message
7. Clients show green badge briefly
8. Clients reload page with fade transition
9. New page loads with latest code
10. Cycle repeats
```

### Build Error → Overlay
```
1. Developer introduces syntax error
2. File watcher detects change
3. Trigger cargo build
4. Build fails with rustc error
5. Parse error output into ErrorOverlay
6. Generate HTML overlay with styles
7. Store in injection config
8. Client requests page (already open)
9. Middleware injects error overlay HTML
10. Client displays modal with error details
11. Developer fixes error
12. Build succeeds → overlay closes → page reloads
```

## Performance Considerations

### Bundle Sizes
- client.js: ~8KB (minified)
- styles.css: ~6KB (minified)
- Total overhead: ~14KB per HTML response

### WebSocket Usage
- Message size: <1KB each
- Ping interval: 15 seconds
- Reconnect backoff: 1s → 1.5s → 2.25s → ... → 30s max

### HTML Injection
- Parse HTML once per response
- Find </body> tag with rfind (O(n))
- String concatenation (efficient)
- No significant overhead

## Security

### HTML Injection
- All error messages escaped with escape_html()
- No user-controlled HTML injection
- Scripts only injected in development mode

### WebSocket
- Localhost-only binding (127.0.0.1)
- No authentication (development only)
- JSON message validation
- Connection limits via OS

### Production Safety
```rust
if cfg!(debug_assertions) {
    // Enable injection
} else {
    // No injection in production
}
```

## Future Enhancements

### Hot Module Replacement
```
File Change → Identify Module
           → Compile Module Only
           → Send HMR Update
           → Client Patches Module
           → No Full Reload
```

### Source Maps
```
Compiled Location → Source Map
                  → Original Location
                  → Accurate Error Display
```

### Error History
```
ErrorOverlay → Store in Timeline
            → Show in UI Panel
            → Navigate History
            → Compare Errors
```

---

This architecture provides:
- ✅ Clean separation of concerns
- ✅ Efficient message passing
- ✅ Scalable design
- ✅ Production-safe defaults
- ✅ Extensible for future features
