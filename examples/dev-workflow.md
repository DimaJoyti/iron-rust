# Iron Development Workflow

Quick reference for using `iron dev` in your daily workflow.

## Quick Start

```bash
# Create new Iron project
iron new my-app
cd my-app

# Start development server
iron dev

# Visit http://localhost:3000
```

## Development Commands

```bash
# Basic dev server
iron dev

# Custom port
iron dev -p 8080

# Don't open browser automatically
iron dev --no-open

# Dev mode with optimizations (for performance testing)
iron dev --release

# Optimize WASM size during development
iron dev --wasm-opt
```

## Typical Workflow

### 1. Start Dev Server
```bash
iron dev
```

Output:
```
🦀 Iron Development Server

   Building...
   ✓ Backend compiled in 2.1s
   ✓ Frontend compiled in 1.8s

   🚀 Ready at http://localhost:3000
   🔄 Watching for changes...
```

### 2. Edit Backend Code
```rust
// src/main.rs
#[tokio::main]
async fn main() {
    println!("Hello from Iron!");  // Add this line
    iron_core::serve().await.unwrap();
}
```

Output:
```
[14:32:01] Backend changed → rebuilding...
   ⚡ Rebuilt in 0.8s
```

Server automatically restarts with new code.

### 3. Edit Frontend Code
```rust
// frontend/app.rs
#[component]
pub fn App() -> impl IntoView {
    view! {
        <h1>"Hello, Iron!"</h1>  // Change this
    }
}
```

Output:
```
[14:33:12] Frontend changed → rebuilding...
   ⚡ Rebuilt in 1.2s
```

WASM rebuilds, page reloads with changes.

### 4. Update Assets
```css
/* static/style.css */
body {
    background: #f0f0f0;  /* Change this */
}
```

Output:
```
[14:34:05] Assets changed → copying...
   ✓ Updated
```

Assets copied to dist, page refreshes.

### 5. Stop Server
Press `Ctrl+C`:
```
🛑 Shutting down...
```

## File Change Detection

| File Location | Type | Action |
|--------------|------|--------|
| `src/**/*.rs` | Backend | Rebuild backend + restart server |
| `frontend/**/*.rs` | Frontend | Rebuild WASM only |
| `src/app/**/*.rs` | Frontend | Rebuild WASM only |
| `static/**/*` | Assets | Copy to dist |
| `Cargo.toml` | Config | Full rebuild |
| `iron.toml` | Config | Full rebuild |

## Performance Tips

### Fast Iteration
```bash
# Default mode - fastest rebuilds
iron dev
```
- Incremental compilation enabled
- No optimizations
- Large WASM files
- ~1-3s rebuild times

### Performance Testing
```bash
# Release mode - test real performance
iron dev --release
```
- Full optimizations
- Smaller WASM
- ~10-30s rebuild times
- Use for benchmarking

### Size Optimization
```bash
# Optimize WASM size
iron dev --wasm-opt
```
- Runs wasm-opt on builds
- Smaller bundle size
- ~5-15s rebuild times
- Use before deployment testing

## Debugging

### View Server Logs
Server stdout/stderr are captured. Add tracing:

```rust
use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    info!("Starting Iron server");
    iron_core::serve().await.unwrap();
}
```

### Build Errors

Frontend error:
```
[14:35:22] Frontend changed → rebuilding...
✗ Build failed: error[E0425]: cannot find value `x` in this scope
 --> frontend/app.rs:5:13
```

Server keeps running, fix error and save.

Backend error:
```
[14:36:10] Backend changed → rebuilding...
✗ Build failed: error[E0425]: cannot find value `y` in this scope
 --> src/main.rs:8:5
```

Server stops, fix error and save to restart.

### Port Conflicts
```bash
# Error: Address already in use
iron dev -p 8080  # Use different port
```

### Slow Rebuilds
```bash
# Clear cargo cache
cargo clean

# Check incremental compilation
echo $CARGO_INCREMENTAL  # Should be 1

# Reduce dependencies
cargo tree  # Review dependency tree
```

## Editor Integration

### VS Code
Install Rust Analyzer extension:
- Automatic error checking
- Clickable error links
- Code completion

`.vscode/tasks.json`:
```json
{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "iron dev",
      "type": "shell",
      "command": "iron dev",
      "isBackground": true,
      "problemMatcher": {
        "pattern": {
          "regexp": ".",
          "file": 1,
          "location": 2,
          "message": 3
        },
        "background": {
          "activeOnStart": true,
          "beginsPattern": "Building",
          "endsPattern": "Ready at"
        }
      }
    }
  ]
}
```

Run with `Ctrl+Shift+B`.

### Terminal Multiplexer (tmux/screen)
```bash
# Split terminal
tmux split-window -h

# Left pane: dev server
iron dev

# Right pane: editor
nvim src/main.rs
```

## Common Patterns

### API Development
```rust
// src/api.rs
#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/hello", get(hello_handler));

    iron_core::serve_with_router(app).await.unwrap();
}

async fn hello_handler() -> &'static str {
    "Hello, API!"
}
```

Save → Backend rebuilds → Server restarts → Test at `http://localhost:3000/api/hello`

### UI Development
```rust
// frontend/components/button.rs
#[component]
pub fn Button(text: String) -> impl IntoView {
    view! {
        <button class="btn">{text}</button>
    }
}
```

Save → Frontend rebuilds → WASM updates → Browser reloads

### Database Changes
```rust
// src/db/schema.rs
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,  // Add field
}
```

Save → Backend rebuilds → Server restarts → Database queries update

## Environment Setup

### Development .env
```bash
# .env
DATABASE_URL=postgres://localhost/iron_dev
RUST_LOG=debug
IRON_ENV=development
```

### Load in dev server
```rust
#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    iron_core::serve().await.unwrap();
}
```

## Keyboard Shortcuts

- `Ctrl+C` - Stop dev server
- `Ctrl+S` - Save file → triggers rebuild
- `Ctrl+R` - Manual browser refresh (if needed)

## Advanced Usage

### Multiple Projects
```bash
# Terminal 1
cd project-a
iron dev -p 3000

# Terminal 2
cd project-b
iron dev -p 3001
```

### Custom Build Script
```bash
#!/bin/bash
# scripts/dev.sh

export RUST_LOG=debug
export DATABASE_URL=postgres://localhost/iron_dev

iron dev --port 8080
```

Make executable:
```bash
chmod +x scripts/dev.sh
./scripts/dev.sh
```

### CI/CD Testing
```bash
# Simulate production build
iron dev --release --wasm-opt

# Run for 60 seconds, then exit
timeout 60 iron dev || true
```

## Troubleshooting Checklist

- [ ] In Iron project directory? (`ls Cargo.toml iron.toml`)
- [ ] Port available? (`lsof -i :3000`)
- [ ] Dependencies installed? (`cargo build`)
- [ ] File saved? (Check editor)
- [ ] Valid Rust syntax? (`cargo check`)
- [ ] Environment variables set? (`env | grep IRON`)
- [ ] Disk space available? (`df -h`)
- [ ] Permissions correct? (`ls -la`)

## Next Steps

1. Read [dev-command.md](../docs/dev-command.md) for detailed architecture
2. Explore [examples/](../examples/) for sample projects
3. Check [CONTRIBUTING.md](../CONTRIBUTING.md) for development guide
4. Join Discord for help and discussions
