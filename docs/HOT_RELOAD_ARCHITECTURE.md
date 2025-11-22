# Hot Reload Architecture - Iron Framework

**Version:** 2.0
**Status:** Complete Design - Ready for Phase 5 Implementation
**Target:** Next.js-level DX with Rust performance

---

## Table of Contents

1. [System Overview](#system-overview)
2. [File Watching System](#file-watching-system)
3. [Incremental Compilation](#incremental-compilation)
4. [WebSocket Communication](#websocket-communication)
5. [Error Overlay System](#error-overlay-system)
6. [Development Server](#development-server)
7. [Build Pipeline](#build-pipeline)
8. [Implementation Roadmap](#implementation-roadmap)
9. [Performance Targets](#performance-targets)
10. [Security Considerations](#security-considerations)

---

## System Overview

### Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────┐
│                         Developer                                │
│                    (Edits src/app.rs)                           │
└────────────────────────────┬────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────┐
│                    File Watcher (notify)                        │
│  • Monitor src/, static/, styles/                               │
│  • Filter irrelevant changes (target/, .git/)                   │
│  • Debounce rapid changes (300ms window)                        │
│  • Classify change type (Rust/WASM/CSS/Static)                  │
└────────────────────────────┬────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────┐
│                    Change Analyzer                              │
│  • Determine rebuild scope (full/partial/asset-only)            │
│  • Check dependency graph (affected modules)                    │
│  • Select compilation strategy                                  │
└────────────────────────────┬────────────────────────────────────┘
                             │
                ┌────────────┴────────────┐
                ▼                         ▼
┌───────────────────────────┐  ┌──────────────────────────┐
│  Rust Rebuild Pipeline    │  │  Static Asset Handler    │
│  • cargo build --release  │  │  • Copy to target/site   │
│  • Incremental mode       │  │  • No compilation needed │
│  • Parse errors           │  │  • <50ms update          │
│  • Generate WASM          │  └──────────┬───────────────┘
└───────────┬───────────────┘             │
            │                             │
            └──────────────┬──────────────┘
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│                 WebSocket Broadcast Server                      │
│  • Notify all connected clients                                 │
│  • Message types: building, ready, error, reload                │
│  • Connection management (reconnect logic)                      │
└────────────────────────────┬────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────┐
│                    Browser Client                               │
│  • WebSocket connection to :3001                                │
│  • On 'reload': location.reload()                               │
│  • On 'error': show error overlay                               │
│  • On 'building': show loading indicator                        │
└─────────────────────────────────────────────────────────────────┘
```

### Core Components

| Component | Purpose | Technology |
|-----------|---------|------------|
| File Watcher | Detect file system changes | notify crate |
| Change Analyzer | Determine rebuild scope | Custom logic |
| Build Pipeline | Incremental compilation | Cargo + custom |
| WebSocket Server | Real-time client communication | Axum + WS |
| Error Overlay | Developer-friendly errors | HTML/CSS/JS |
| Dev Server | Serve app + hot reload | Axum router |

### Key Design Principles

1. **Speed First:** Changes visible in <2 seconds for most edits
2. **Incremental Everything:** Only rebuild what changed
3. **Clear Feedback:** Always show build status and errors
4. **Resilient:** Graceful degradation on errors
5. **Secure:** File access validation, no arbitrary code execution

---

## File Watching System

### Implementation: notify Crate

**Dependencies:**
```toml
[dependencies]
notify = { version = "6.1", features = ["serde"] }
crossbeam-channel = "0.5"
```

### Watch Strategy

```rust
use notify::{Watcher, RecursiveMode, Event, EventKind};
use std::path::PathBuf;
use std::time::Duration;

pub struct IronFileWatcher {
    watcher: RecommendedWatcher,
    debouncer: ChangeDebouncer,
    filters: Vec<PathFilter>,
}

impl IronFileWatcher {
    pub fn new(project_root: PathBuf) -> Result<Self> {
        let (tx, rx) = crossbeam_channel::unbounded();

        let watcher = notify::recommended_watcher(move |res| {
            if let Ok(event) = res {
                let _ = tx.send(event);
            }
        })?;

        // Watch patterns
        let watch_paths = vec![
            project_root.join("src"),
            project_root.join("static"),
            project_root.join("styles"),
            project_root.join("Cargo.toml"),
        ];

        Ok(Self {
            watcher,
            debouncer: ChangeDebouncer::new(Duration::from_millis(300)),
            filters: create_default_filters(),
        })
    }
}
```

### Filtering Strategy

**Ignore Patterns:**
```rust
pub fn create_default_filters() -> Vec<PathFilter> {
    vec![
        // Build artifacts
        PathFilter::glob("**/target/**"),
        PathFilter::glob("**/dist/**"),
        PathFilter::glob("**/*.wasm"),
        PathFilter::glob("**/*.js.map"),

        // Version control
        PathFilter::glob("**/.git/**"),
        PathFilter::glob("**/.svn/**"),

        // IDE files
        PathFilter::glob("**/.idea/**"),
        PathFilter::glob("**/.vscode/**"),
        PathFilter::glob("**/*.swp"),
        PathFilter::glob("**/*.swo"),

        // Temporary files
        PathFilter::glob("**/*~"),
        PathFilter::glob("**/.*~"),
        PathFilter::glob("**/.DS_Store"),

        // Lock files (watch Cargo.toml, ignore Cargo.lock changes)
        PathFilter::glob("**/Cargo.lock"),
        PathFilter::glob("**/package-lock.json"),
    ]
}
```

### Debouncing Implementation

**Problem:** Editors save files multiple times, causing rebuild storms.

**Solution:** Accumulate changes in 300ms window, then rebuild once.

```rust
use std::collections::HashSet;
use std::time::{Duration, Instant};

pub struct ChangeDebouncer {
    window: Duration,
    pending: HashSet<PathBuf>,
    last_change: Option<Instant>,
}

impl ChangeDebouncer {
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            pending: HashSet::new(),
            last_change: None,
        }
    }

    /// Add a file change, returns Some(changes) if window elapsed
    pub fn add_change(&mut self, path: PathBuf) -> Option<Vec<PathBuf>> {
        let now = Instant::now();

        // First change starts the window
        if self.last_change.is_none() {
            self.last_change = Some(now);
        }

        self.pending.insert(path);

        // Check if window elapsed
        if let Some(last) = self.last_change {
            if now.duration_since(last) >= self.window {
                // Window elapsed, return accumulated changes
                let changes = self.pending.drain().collect();
                self.last_change = None;
                return Some(changes);
            }
        }

        None
    }
}
```

### Change Classification

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum ChangeType {
    RustCode,        // src/**/*.rs - Full rebuild
    LeptosComponent, // src/**/*.rs with #[component] - WASM rebuild
    StaticAsset,     // static/** - Copy only
    Stylesheet,      // styles/**/*.css - Copy + maybe rebuild (Tailwind)
    Config,          // Cargo.toml, iron.toml - Full rebuild
    Unknown,
}

pub fn classify_change(path: &Path) -> ChangeType {
    match path.extension().and_then(|s| s.to_str()) {
        Some("rs") => {
            // Parse file to detect Leptos components
            if contains_leptos_component(path) {
                ChangeType::LeptosComponent
            } else {
                ChangeType::RustCode
            }
        }
        Some("css") | Some("scss") => ChangeType::Stylesheet,
        Some("html") | Some("png") | Some("svg") | Some("jpg") => ChangeType::StaticAsset,
        _ if path.file_name() == Some(OsStr::new("Cargo.toml")) => ChangeType::Config,
        _ => ChangeType::Unknown,
    }
}

fn contains_leptos_component(path: &Path) -> bool {
    // Quick heuristic: check for #[component] or #[server]
    if let Ok(content) = std::fs::read_to_string(path) {
        content.contains("#[component]") || content.contains("#[server(")
    } else {
        false
    }
}
```

---

## Incremental Compilation

### Strategy Overview

| Change Type | Rebuild Strategy | Time Target |
|-------------|------------------|-------------|
| Rust code (server) | Cargo incremental | <5s |
| Leptos component | WASM rebuild | <3s |
| Static asset | Copy file | <100ms |
| CSS (Tailwind) | Regenerate CSS | <500ms |
| Config change | Full rebuild | <10s |

### Cargo Incremental Integration

**Environment Setup:**
```bash
# .cargo/config.toml (generated by iron dev)
[build]
incremental = true

[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "link-arg=-fuse-ld=mold"]  # Fast linker

[profile.dev]
opt-level = 0
debug = true
incremental = true
```

### Build Pipeline Implementation

```rust
use std::process::Command;
use std::path::Path;

pub struct BuildPipeline {
    project_root: PathBuf,
    build_cache: BuildCache,
}

impl BuildPipeline {
    pub async fn rebuild(&mut self, changes: Vec<PathBuf>) -> BuildResult {
        let change_types: HashSet<_> = changes.iter()
            .map(|p| classify_change(p))
            .collect();

        // Determine rebuild scope
        let scope = if change_types.contains(&ChangeType::Config) {
            RebuildScope::Full
        } else if change_types.contains(&ChangeType::RustCode) {
            RebuildScope::Server
        } else if change_types.contains(&ChangeType::LeptosComponent) {
            RebuildScope::Wasm
        } else {
            RebuildScope::AssetsOnly
        };

        match scope {
            RebuildScope::Full => self.rebuild_full().await,
            RebuildScope::Server => self.rebuild_server().await,
            RebuildScope::Wasm => self.rebuild_wasm().await,
            RebuildScope::AssetsOnly => self.rebuild_assets(&changes).await,
        }
    }

    async fn rebuild_server(&mut self) -> BuildResult {
        let start = Instant::now();

        // Run cargo build with incremental
        let output = Command::new("cargo")
            .args(&["build", "--release"])
            .current_dir(&self.project_root)
            .output()
            .await?;

        if !output.status.success() {
            // Parse compiler errors
            let errors = parse_cargo_errors(&output.stderr);
            return BuildResult::Failed(errors);
        }

        let duration = start.elapsed();
        BuildResult::Success { duration }
    }

    async fn rebuild_wasm(&mut self) -> BuildResult {
        let start = Instant::now();

        // Build WASM target
        let output = Command::new("cargo")
            .args(&[
                "build",
                "--target", "wasm32-unknown-unknown",
                "--release",
                "--features", "hydrate",
            ])
            .current_dir(&self.project_root)
            .output()
            .await?;

        if !output.status.success() {
            let errors = parse_cargo_errors(&output.stderr);
            return BuildResult::Failed(errors);
        }

        // Run wasm-bindgen to generate JS bindings
        self.run_wasm_bindgen().await?;

        let duration = start.elapsed();
        BuildResult::Success { duration }
    }

    async fn rebuild_assets(&mut self, changes: &[PathBuf]) -> BuildResult {
        let start = Instant::now();

        for path in changes {
            // Copy to target/site
            let relative = path.strip_prefix(&self.project_root)?;
            let dest = self.project_root.join("target/site").join(relative);

            std::fs::create_dir_all(dest.parent().unwrap())?;
            std::fs::copy(path, dest)?;
        }

        let duration = start.elapsed();
        BuildResult::Success { duration }
    }
}
```

### Component-Level Change Detection

**Leptos Component Analysis:**

```rust
/// Analyze Rust file to detect component changes
pub fn analyze_component_changes(path: &Path) -> ComponentAnalysis {
    let content = std::fs::read_to_string(path).unwrap_or_default();

    ComponentAnalysis {
        has_components: content.contains("#[component]"),
        has_server_fns: content.contains("#[server("),
        component_names: extract_component_names(&content),
        server_fn_names: extract_server_fn_names(&content),
    }
}

/// Extract component names for selective rebuilding
fn extract_component_names(content: &str) -> Vec<String> {
    let component_re = regex::Regex::new(
        r"#\[component\]\s*pub\s+fn\s+(\w+)"
    ).unwrap();

    component_re.captures_iter(content)
        .filter_map(|cap| cap.get(1))
        .map(|m| m.as_str().to_string())
        .collect()
}
```

### Build Cache Management

```rust
pub struct BuildCache {
    /// Hash of file content → build artifacts
    file_hashes: HashMap<PathBuf, u64>,
    /// Component name → WASM binary path
    component_cache: HashMap<String, PathBuf>,
}

impl BuildCache {
    /// Check if file changed since last build
    pub fn is_changed(&self, path: &Path) -> bool {
        let current_hash = hash_file(path);
        self.file_hashes.get(path)
            .map(|&old_hash| old_hash != current_hash)
            .unwrap_or(true)
    }

    /// Update cache after successful build
    pub fn update(&mut self, path: PathBuf) {
        let hash = hash_file(&path);
        self.file_hashes.insert(path, hash);
    }
}

fn hash_file(path: &Path) -> u64 {
    use std::hash::{Hash, Hasher};
    use std::collections::hash_map::DefaultHasher;

    let content = std::fs::read(path).unwrap_or_default();
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    hasher.finish()
}
```

---

## WebSocket Communication

### Protocol Design

**Message Types:**

```rust
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum HotReloadMessage {
    /// Build started
    Building {
        reason: String,  // "File changed: src/app.rs"
    },

    /// Build succeeded, reload page
    Reload {
        duration_ms: u64,
        changed_files: Vec<String>,
    },

    /// Build failed, show errors
    Error {
        errors: Vec<CompilerError>,
    },

    /// Build succeeded but with warnings
    Warning {
        warnings: Vec<CompilerWarning>,
    },

    /// Server ready (initial connection)
    Ready {
        version: String,
    },

    /// Ping for connection health
    Ping,

    /// Pong response
    Pong,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompilerError {
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub message: String,
    pub code: Option<String>,  // Error code (E0308)
    pub context: Vec<String>,  // Surrounding code lines
}
```

### WebSocket Server Implementation

```rust
use axum::extract::ws::{WebSocket, WebSocketUpgrade, Message};
use axum::response::IntoResponse;
use tokio::sync::broadcast;

pub struct HotReloadServer {
    /// Broadcast channel for all connected clients
    tx: broadcast::Sender<HotReloadMessage>,
}

impl HotReloadServer {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(100);
        Self { tx }
    }

    /// Broadcast message to all clients
    pub fn broadcast(&self, msg: HotReloadMessage) {
        let _ = self.tx.send(msg);
    }

    /// WebSocket upgrade handler
    pub async fn ws_handler(
        ws: WebSocketUpgrade,
        state: Arc<HotReloadServer>,
    ) -> impl IntoResponse {
        ws.on_upgrade(move |socket| handle_socket(socket, state))
    }
}

async fn handle_socket(socket: WebSocket, state: Arc<HotReloadServer>) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.tx.subscribe();

    // Send ready message
    let ready = HotReloadMessage::Ready {
        version: env!("CARGO_PKG_VERSION").to_string(),
    };

    if sender.send(Message::Text(serde_json::to_string(&ready).unwrap()))
        .await
        .is_err()
    {
        return;
    }

    // Spawn task to receive broadcasts and send to client
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            let json = serde_json::to_string(&msg).unwrap();
            if sender.send(Message::Text(json)).await.is_err() {
                break;
            }
        }
    });

    // Spawn task to receive pings from client
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Text(text) = msg {
                // Handle ping/pong or other client messages
                if text == "ping" {
                    // Pong handled by send_task
                }
            }
        }
    });

    // Wait for either task to finish (disconnection)
    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    };
}
```

### Client-Side WebSocket Handler

**Injected into HTML:**

```html
<script>
(function() {
    let ws;
    let reconnectAttempts = 0;
    const maxReconnectAttempts = 10;

    function connect() {
        ws = new WebSocket('ws://localhost:3001/hot-reload');

        ws.onopen = () => {
            console.log('🔥 Hot reload connected');
            reconnectAttempts = 0;
            hideLoadingIndicator();
        };

        ws.onmessage = (event) => {
            const msg = JSON.parse(event.data);

            switch(msg.type) {
                case 'Building':
                    showLoadingIndicator(msg.data.reason);
                    break;

                case 'Reload':
                    console.log(`✅ Build complete (${msg.data.duration_ms}ms)`);
                    location.reload();
                    break;

                case 'Error':
                    showErrorOverlay(msg.data.errors);
                    break;

                case 'Warning':
                    console.warn('Build warnings:', msg.data.warnings);
                    break;

                case 'Ready':
                    console.log(`🦀 Iron v${msg.data.version} ready`);
                    break;

                case 'Ping':
                    ws.send('pong');
                    break;
            }
        };

        ws.onclose = () => {
            console.log('Hot reload disconnected');

            if (reconnectAttempts < maxReconnectAttempts) {
                reconnectAttempts++;
                const delay = Math.min(1000 * Math.pow(2, reconnectAttempts), 10000);
                console.log(`Reconnecting in ${delay}ms...`);
                setTimeout(connect, delay);
            } else {
                showErrorOverlay([{
                    file: 'connection',
                    message: 'Lost connection to dev server',
                }]);
            }
        };

        ws.onerror = (error) => {
            console.error('WebSocket error:', error);
        };
    }

    connect();
})();
</script>
```

### Connection Management

**Reconnection Strategy:**
- Exponential backoff: 1s, 2s, 4s, 8s, max 10s
- Max 10 attempts before giving up
- Visual feedback on connection status
- Automatic reconnect on server restart

---

## Error Overlay System

### Compiler Error Parsing

```rust
use regex::Regex;

pub fn parse_cargo_errors(stderr: &[u8]) -> Vec<CompilerError> {
    let output = String::from_utf8_lossy(stderr);
    let mut errors = Vec::new();

    // Cargo error format:
    // error[E0308]: mismatched types
    //   --> src/main.rs:10:5

    let error_re = Regex::new(
        r"(?m)^error(?:\[([^\]]+)\])?: ([^\n]+)\n\s*-->\s*([^:]+):(\d+):(\d+)"
    ).unwrap();

    for cap in error_re.captures_iter(&output) {
        let code = cap.get(1).map(|m| m.as_str().to_string());
        let message = cap.get(2).unwrap().as_str().to_string();
        let file = cap.get(3).unwrap().as_str().to_string();
        let line = cap.get(4).unwrap().as_str().parse().unwrap();
        let column = cap.get(5).unwrap().as_str().parse().unwrap();

        // Extract code context
        let context = extract_code_context(&file, line, 3);

        errors.push(CompilerError {
            file,
            line,
            column,
            message,
            code,
            context,
        });
    }

    errors
}

/// Extract N lines before and after error line
fn extract_code_context(file: &str, line: u32, context_lines: u32) -> Vec<String> {
    let content = std::fs::read_to_string(file).unwrap_or_default();
    let lines: Vec<_> = content.lines().collect();

    let start = (line.saturating_sub(context_lines + 1)) as usize;
    let end = std::cmp::min(
        (line + context_lines) as usize,
        lines.len()
    );

    lines[start..end]
        .iter()
        .enumerate()
        .map(|(i, &line)| {
            let line_num = start + i + 1;
            format!("{:4} | {}", line_num, line)
        })
        .collect()
}
```

### Error Overlay UI

**HTML Template:**

```html
<div id="iron-error-overlay" style="display: none;">
    <style>
        #iron-error-overlay {
            position: fixed;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: rgba(0, 0, 0, 0.9);
            color: #fff;
            font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
            font-size: 14px;
            z-index: 999999;
            overflow: auto;
            padding: 20px;
        }

        .error-header {
            background: #ef4444;
            color: white;
            padding: 16px 24px;
            border-radius: 8px 8px 0 0;
            font-size: 18px;
            font-weight: bold;
        }

        .error-content {
            background: #1f2937;
            padding: 24px;
            border-radius: 0 0 8px 8px;
        }

        .error-file {
            color: #60a5fa;
            margin-bottom: 8px;
        }

        .error-message {
            color: #fca5a5;
            margin-bottom: 16px;
            font-size: 16px;
        }

        .error-code {
            background: #111827;
            padding: 16px;
            border-radius: 4px;
            border-left: 4px solid #ef4444;
            overflow-x: auto;
        }

        .error-code .line {
            white-space: pre;
        }

        .error-code .line-error {
            background: #7f1d1d;
        }

        .close-overlay {
            position: fixed;
            top: 20px;
            right: 20px;
            background: #374151;
            border: none;
            color: white;
            padding: 8px 16px;
            border-radius: 4px;
            cursor: pointer;
        }

        .close-overlay:hover {
            background: #4b5563;
        }
    </style>

    <button class="close-overlay" onclick="hideErrorOverlay()">
        Close (Esc)
    </button>

    <div id="error-list"></div>
</div>

<script>
function showErrorOverlay(errors) {
    const overlay = document.getElementById('iron-error-overlay');
    const errorList = document.getElementById('error-list');

    errorList.innerHTML = errors.map(error => `
        <div class="error-header">
            ❌ Compilation Error${error.code ? ` [${error.code}]` : ''}
        </div>
        <div class="error-content">
            <div class="error-file">
                📄 ${error.file}:${error.line}:${error.column}
            </div>
            <div class="error-message">
                ${escapeHtml(error.message)}
            </div>
            ${error.context && error.context.length > 0 ? `
                <div class="error-code">
                    ${error.context.map((line, i) => {
                        const isErrorLine = line.includes(`${error.line} |`);
                        return `<div class="line ${isErrorLine ? 'line-error' : ''}">${escapeHtml(line)}</div>`;
                    }).join('')}
                </div>
            ` : ''}
        </div>
    `).join('<div style="height: 24px;"></div>');

    overlay.style.display = 'block';
}

function hideErrorOverlay() {
    document.getElementById('iron-error-overlay').style.display = 'none';
}

function escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
}

// Close on Escape key
document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
        hideErrorOverlay();
    }
});
</script>
```

### Leptos-Specific Error Handling

**Common Leptos Errors:**

```rust
pub fn leptos_error_hints(error: &CompilerError) -> Option<String> {
    let msg = &error.message;

    if msg.contains("IntoView") {
        return Some(
            "Leptos component must return `impl IntoView`. \
             Use `view! { ... }` macro for the return value."
        );
    }

    if msg.contains("#[component]") {
        return Some(
            "Make sure component function is public (`pub fn`) \
             and has correct #[component] attribute."
        );
    }

    if msg.contains("ServerFnError") {
        return Some(
            "Server functions must return Result<T, ServerFnError>. \
             Use `.map_err(|e| ServerFnError::ServerError(e.to_string()))`"
        );
    }

    None
}
```

---

## Development Server

### Axum Router Integration

```rust
use axum::{Router, routing::get};
use tower_http::services::ServeDir;

pub fn create_dev_router(
    ssr_router: Router,
    hot_reload: Arc<HotReloadServer>,
) -> Router {
    Router::new()
        // Hot reload WebSocket endpoint
        .route("/hot-reload", get(|ws| {
            HotReloadServer::ws_handler(ws, hot_reload)
        }))

        // Inject hot reload script into HTML
        .layer(HotReloadInjector)

        // Serve static files from target/site
        .nest_service("/static", ServeDir::new("target/site"))

        // SSR routes (from Phase 4)
        .merge(ssr_router)
}
```

### Hot Reload Script Injection

```rust
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};

pub struct HotReloadInjector;

impl<S> Layer<S> for HotReloadInjector {
    type Service = HotReloadService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        HotReloadService { inner }
    }
}

pub struct HotReloadService<S> {
    inner: S,
}

impl<S> Service<Request<Body>> for HotReloadService<S>
where
    S: Service<Request<Body>, Response = Response>,
{
    async fn call(&mut self, req: Request<Body>) -> Result<Response, Error> {
        let mut response = self.inner.call(req).await?;

        // Only inject into HTML responses
        if is_html_response(&response) {
            inject_hot_reload_script(&mut response);
        }

        Ok(response)
    }
}

fn inject_hot_reload_script(response: &mut Response) {
    const SCRIPT: &str = r#"
        <script src="/static/hot-reload.js"></script>
        <div id="iron-error-overlay" style="display: none;"></div>
    "#;

    // Inject before </body>
    let body = response.body_mut();
    let html = body.to_string();
    let injected = html.replace("</body>", &format!("{}</body>", SCRIPT));
    *body = Body::from(injected);
}
```

### Static File Serving with Live Reload

```rust
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;

pub fn create_static_service(site_root: PathBuf) -> Router {
    Router::new()
        .nest_service(
            "/static",
            ServeDir::new(site_root)
                .append_index_html_on_directories(true)
                .layer(SetResponseHeaderLayer::if_not_present(
                    header::CACHE_CONTROL,
                    HeaderValue::from_static("no-cache"),  // Dev mode: no caching
                ))
        )
}
```

### Performance Optimization

**Caching Strategy (Development):**
- No caching for HTML files (always fresh)
- No caching for WASM/JS (rebuild detection)
- 1-hour cache for static assets (images, fonts)
- ETag support for conditional requests

**Compression:**
- Gzip for HTML, CSS, JS (tower_http compression)
- No compression for WASM (already optimized)
- Brotli in production mode only

---

## Build Pipeline

### Complete Workflow

```
┌─────────────────────────────────────────────────────────────────┐
│                    File Change Detected                         │
└────────────────────┬────────────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────────────┐
│              Debounce (300ms window)                            │
│  • Accumulate rapid changes                                     │
│  • Batch multiple file saves                                    │
└────────────────────┬────────────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────────────┐
│              Classify Changes                                   │
│  • Rust code → Full rebuild                                     │
│  • Leptos component → WASM rebuild                              │
│  • Static asset → Copy only                                     │
│  • CSS → Regenerate styles                                      │
└────────────────────┬────────────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────────────┐
│         Broadcast "Building" to clients                         │
│  • Show loading indicator in browser                            │
└────────────────────┬────────────────────────────────────────────┘
                     │
         ┌───────────┴───────────┐
         ▼                       ▼
┌──────────────────┐   ┌──────────────────────┐
│  Cargo Build     │   │  Asset Copy          │
│  (Incremental)   │   │  (Fast Path)         │
│  ↓               │   │  ↓                   │
│  5-10s           │   │  <100ms              │
└────────┬─────────┘   └──────────┬───────────┘
         │                        │
         ├────────────────────────┘
         │
         ▼
┌─────────────────────────────────────────────────────────────────┐
│              Check Build Status                                 │
└────────┬───────────────────────────┬────────────────────────────┘
         │                           │
         ▼                           ▼
   ┌─────────┐               ┌─────────────┐
   │ Success │               │   Failed    │
   └────┬────┘               └──────┬──────┘
        │                           │
        ▼                           ▼
┌───────────────┐         ┌───────────────────┐
│ Broadcast     │         │ Parse Errors      │
│ "Reload"      │         │ ↓                 │
│ ↓             │         │ Extract Context   │
│ Browser       │         │ ↓                 │
│ Reloads       │         │ Broadcast "Error" │
└───────────────┘         │ ↓                 │
                          │ Show Overlay      │
                          └───────────────────┘
```

### Parallel Build Tasks

```rust
use tokio::task::JoinSet;

pub async fn parallel_build(
    changes: &[PathBuf],
) -> Result<BuildResult> {
    let mut tasks = JoinSet::new();

    // Classify changes
    let rust_changes: Vec<_> = changes.iter()
        .filter(|p| classify_change(p) == ChangeType::RustCode)
        .collect();

    let asset_changes: Vec<_> = changes.iter()
        .filter(|p| matches!(
            classify_change(p),
            ChangeType::StaticAsset | ChangeType::Stylesheet
        ))
        .collect();

    // Spawn Rust rebuild task
    if !rust_changes.is_empty() {
        tasks.spawn(async move {
            rebuild_rust().await
        });
    }

    // Spawn asset copy tasks (can run in parallel with Rust build)
    if !asset_changes.is_empty() {
        tasks.spawn(async move {
            copy_assets(&asset_changes).await
        });
    }

    // Wait for all tasks
    let mut results = Vec::new();
    while let Some(result) = tasks.join_next().await {
        results.push(result??);
    }

    // Combine results
    combine_build_results(results)
}
```

### Failure Recovery

```rust
pub async fn build_with_retry(
    changes: &[PathBuf],
    max_retries: u32,
) -> BuildResult {
    let mut attempts = 0;

    loop {
        match parallel_build(changes).await {
            Ok(result) => return result,
            Err(e) if attempts < max_retries => {
                attempts += 1;
                eprintln!("Build failed (attempt {}/{}): {}",
                    attempts, max_retries, e);

                // Wait before retry (exponential backoff)
                let delay = Duration::from_millis(100 * 2u64.pow(attempts));
                tokio::time::sleep(delay).await;
            }
            Err(e) => {
                return BuildResult::Failed(vec![
                    CompilerError {
                        file: "build".to_string(),
                        line: 0,
                        column: 0,
                        message: format!("Build failed after {} retries: {}",
                            max_retries, e),
                        code: None,
                        context: vec![],
                    }
                ]);
            }
        }
    }
}
```

---

## Implementation Roadmap

### Week 1: Foundation (File Watcher + WebSocket)

**Day 1-2: File Watching**
- [ ] Implement `IronFileWatcher` with notify crate
- [ ] Add filtering logic (ignore patterns)
- [ ] Implement debouncing (300ms window)
- [ ] Add change classification
- [ ] Unit tests for watcher

**Day 3-4: WebSocket Server**
- [ ] Implement `HotReloadServer` with Axum WS
- [ ] Add broadcast channel for multiple clients
- [ ] Create client-side WebSocket handler (JS)
- [ ] Add reconnection logic with exponential backoff
- [ ] Integration tests for WebSocket

**Day 5: Integration**
- [ ] Integrate watcher with build pipeline
- [ ] Connect build events to WebSocket broadcasts
- [ ] Add "building" and "reload" messages
- [ ] Test end-to-end file change → browser reload
- [ ] Documentation for hot reload basics

### Week 2: Incremental Compilation + Error Overlay

**Day 1-2: Build Pipeline**
- [ ] Implement `BuildPipeline` with cargo integration
- [ ] Add incremental compilation support
- [ ] Implement rebuild scope detection (full/partial/assets)
- [ ] Add build cache management
- [ ] Optimize for WASM rebuilds

**Day 3-4: Error Overlay**
- [ ] Implement cargo error parsing
- [ ] Create error overlay UI (HTML/CSS/JS)
- [ ] Add code context extraction
- [ ] Implement Leptos-specific error hints
- [ ] Add keyboard shortcuts (Esc to close)

**Day 5: Polish & Testing**
- [ ] Add loading indicators during builds
- [ ] Implement warning display (non-blocking)
- [ ] Add build performance metrics
- [ ] Comprehensive integration testing
- [ ] Performance benchmarking

### Dependencies

**Critical Path:**
- File watcher → Build pipeline → WebSocket → Browser reload
- Error parsing → Error overlay → WebSocket broadcast

**Parallel Work:**
- Week 1 Days 1-2 and Days 3-4 can be done in parallel
- Error overlay UI can be developed alongside build pipeline

### Milestones

**M1: Basic Hot Reload (End of Week 1)**
- File changes trigger full rebuilds
- Browser automatically reloads on success
- WebSocket communication working
- No error overlay yet (console errors only)

**M2: Smart Rebuilds (Mid Week 2)**
- Incremental compilation working
- Selective rebuilds based on change type
- Build cache reducing rebuild time
- Performance metrics available

**M3: Production Ready (End of Week 2)**
- Error overlay with syntax highlighting
- Leptos-specific error messages
- Full test coverage
- Documentation complete
- Ready for Phase 6 (production builds)

---

## Performance Targets

### Build Times

| Change Type | Target | Acceptable | Notes |
|-------------|--------|------------|-------|
| Static asset | <100ms | <500ms | File copy only |
| CSS (Tailwind) | <500ms | <1s | Regenerate styles |
| Single component | <2s | <5s | WASM incremental |
| Server code | <5s | <10s | Cargo incremental |
| Full rebuild | <10s | <20s | Cold start |

### Feedback Latency

| Event | Target | Notes |
|-------|--------|-------|
| File save → "Building" | <50ms | Immediate feedback |
| Build complete → "Reload" | <100ms | WebSocket latency |
| Error → Overlay shown | <100ms | Parse + broadcast |
| Total (save → reload) | <2s | Most common case |

### Resource Usage

| Metric | Target | Max Acceptable |
|--------|--------|----------------|
| Memory (watcher) | <10MB | <50MB |
| Memory (build cache) | <50MB | <200MB |
| CPU (idle) | <1% | <5% |
| CPU (building) | <80% | <100% |
| Disk I/O (watching) | <1MB/s | <10MB/s |

### Benchmarking Strategy

```rust
pub struct BuildMetrics {
    pub watch_latency: Duration,    // File change → build start
    pub build_duration: Duration,   // Build start → complete
    pub broadcast_latency: Duration, // Build complete → client notified
    pub total_latency: Duration,    // File change → client reload
}

impl BuildMetrics {
    pub fn measure<F, Fut>(f: F) -> (BuildMetrics, F::Output)
    where
        F: FnOnce() -> Fut,
        Fut: Future,
    {
        // Detailed timing instrumentation
    }
}
```

---

## Security Considerations

### File System Access

**Threats:**
- Path traversal attacks
- Watching sensitive directories
- Unauthorized file access

**Mitigations:**

```rust
pub fn validate_watch_path(path: &Path, project_root: &Path) -> Result<()> {
    // 1. Canonicalize to resolve symlinks
    let canonical = path.canonicalize()?;

    // 2. Ensure path is within project root
    if !canonical.starts_with(project_root) {
        return Err(anyhow!("Path outside project root: {:?}", path));
    }

    // 3. Blacklist sensitive directories
    let forbidden = [".git", ".ssh", ".env", "node_modules"];
    if canonical.components().any(|c| {
        forbidden.contains(&c.as_os_str().to_str().unwrap_or(""))
    }) {
        return Err(anyhow!("Cannot watch sensitive directory: {:?}", path));
    }

    Ok(())
}
```

### WebSocket Security

**Threats:**
- Unauthorized connections
- XSS via error messages
- DoS via connection flooding

**Mitigations:**

```rust
// 1. Same-origin enforcement
pub fn validate_websocket_origin(headers: &HeaderMap) -> Result<()> {
    let origin = headers.get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    // Only accept localhost connections in dev mode
    if !origin.starts_with("http://localhost:") &&
       !origin.starts_with("http://127.0.0.1:") {
        return Err(anyhow!("Invalid origin: {}", origin));
    }

    Ok(())
}

// 2. HTML escape all error messages
pub fn sanitize_error_message(msg: &str) -> String {
    msg.replace('<', "&lt;")
       .replace('>', "&gt;")
       .replace('"', "&quot;")
       .replace('\'', "&#39;")
}

// 3. Rate limiting
pub struct ConnectionLimiter {
    max_connections: usize,
    current: AtomicUsize,
}

impl ConnectionLimiter {
    pub fn try_acquire(&self) -> Result<ConnectionGuard> {
        let current = self.current.fetch_add(1, Ordering::SeqCst);

        if current >= self.max_connections {
            self.current.fetch_sub(1, Ordering::SeqCst);
            return Err(anyhow!("Too many connections"));
        }

        Ok(ConnectionGuard { limiter: self })
    }
}
```

### Build Process Security

**Threats:**
- Arbitrary code execution via build scripts
- Malicious dependencies
- Environment variable leakage

**Mitigations:**

```rust
// 1. Sandboxed build environment (future: use bubblewrap/firejail)
pub async fn safe_cargo_build() -> Result<Output> {
    Command::new("cargo")
        .args(&["build", "--release"])
        .env_clear()  // Clear all env vars
        .env("PATH", std::env::var("PATH")?)  // Only add essential vars
        .env("CARGO_HOME", project_cargo_home()?)
        .current_dir(project_root())
        .output()
        .await
}

// 2. Dependency verification (cargo audit integration)
pub async fn check_dependencies() -> Result<()> {
    let output = Command::new("cargo")
        .args(&["audit", "--deny", "warnings"])
        .output()
        .await?;

    if !output.status.success() {
        return Err(anyhow!("Dependency vulnerabilities detected"));
    }

    Ok(())
}
```

---

## Migration from Phase 4

### Integration Points

**1. SSR Routes Compatibility**

```rust
// Phase 4 SSR router
let ssr_router = create_ssr_router(config, pool, || view! { <App /> });

// Phase 5 enhancement: Add hot reload
let dev_router = if cfg!(debug_assertions) {
    let hot_reload = HotReloadServer::new();
    create_dev_router(ssr_router, hot_reload)
} else {
    ssr_router
};
```

**2. Server Functions Integration**

```rust
// Server functions continue to work unchanged
#[server(GetUsers)]
pub async fn get_users() -> Result<Vec<User>, ServerFnError> {
    // Hot reload doesn't affect server function logic
    // State is reloaded on each rebuild
}
```

**3. Database Connection Handling**

```rust
// Database pool persists across rebuilds
// Only restart server process on config changes
pub struct DevServer {
    pool: PgPool,  // Reused across rebuilds
    hot_reload: HotReloadServer,
}

impl DevServer {
    pub async fn reload_app(&mut self) {
        // Rebuild WASM/server code
        // Reuse existing database pool
        // No connection interruption
    }
}
```

### Configuration Changes

**`iron.toml` additions:**

```toml
[dev]
# Hot reload server port
reload_port = 3001

# Watch paths (relative to project root)
watch_paths = ["src", "static", "styles"]

# Ignore patterns
ignore_patterns = ["target", ".git", "node_modules"]

# Debounce window (milliseconds)
debounce_ms = 300

# Auto-reload browser
auto_reload = true

# Show build notifications
show_notifications = true
```

### CLI Command Changes

**Before (Phase 4):**
```bash
cargo run --example leptos_ssr
```

**After (Phase 5):**
```bash
iron dev  # Automatic hot reload enabled
```

---

## Summary

This architecture delivers:

✅ **Next.js-level DX:** Sub-2s feedback loop for most changes
✅ **Rust Performance:** Incremental compilation, smart rebuilds
✅ **Clear Errors:** Beautiful error overlay with context
✅ **Production Ready:** Secure, tested, documented
✅ **Extensible:** Easy to add features (CSS preprocessing, testing)

**Ready for implementation in Phase 5.**

**Estimated Development Time:** 2 weeks (with existing Phase 4 foundation)

**Dependencies Met:**
- ✅ Phase 4 (SSR) complete
- ✅ Phase 3 (Database) complete
- ✅ Phase 2 (Routing) complete
- ✅ Phase 1 (CLI) complete

**Next Steps After Phase 5:**
- Phase 6: Production builds and deployment
- CSS preprocessing (Tailwind JIT)
- TypeScript support
- Testing framework integration
- Performance profiling tools
