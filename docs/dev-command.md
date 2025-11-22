# Iron Dev Command

Production-ready development server with hot reload, incremental builds, and optimized developer workflow.

## Features

### 🔄 Hot Reload
- **Automatic rebuilds** on file changes
- **Smart change detection** - only rebuild what changed
- **Debouncing** - ignores rapid successive changes (500ms window)
- **Graceful server restart** - zero downtime during backend changes
- **Browser auto-open** - optional automatic browser launch

### ⚡ Performance
- **Incremental compilation** - `CARGO_INCREMENTAL=1`
- **Parallel builds** - backend and frontend can build concurrently
- **WASM caching** - frontend WASM only rebuilds when needed
- **Target rebuild time** - <3s for typical changes

### 🎯 Smart Build Pipeline
- **Backend changes** (`.rs` in `src/`) → rebuild backend + restart server
- **Frontend changes** (`.rs` in `frontend/` or `src/app/`) → rebuild WASM only
- **Asset changes** (`static/`) → copy to dist + reload
- **Config changes** (`Cargo.toml`, `iron.toml`) → full rebuild

### 📊 Developer Feedback
- Clean terminal output with build status
- Progress spinners during builds
- Colored output for different change types
- Build time reporting ("⚡ Rebuilt in 1.2s")
- Prominent error messages with file:line links

## Usage

### Basic Usage
```bash
# Start dev server on default port (3000)
iron dev

# Custom port
iron dev --port 8080

# Don't auto-open browser
iron dev --no-open

# Development with optimizations (slower builds, faster runtime)
iron dev --release

# Optimize WASM during development (slower builds, smaller WASM)
iron dev --wasm-opt
```

### Command Line Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--port` | `-p` | Server port | `3000` |
| `--no-open` | - | Don't auto-open browser | `false` |
| `--release` | - | Development with optimizations | `false` |
| `--wasm-opt` | - | Optimize WASM during development | `false` |

## Example Output

```
🦀 Iron Development Server

   Building...
   ✓ Backend compiled in 2.1s
   ✓ Frontend compiled in 1.8s

   🚀 Ready at http://localhost:3000
   🔄 Watching for changes... (Press Ctrl+C to stop)

[14:32:01] Backend changed → rebuilding...
   ⚡ Rebuilt in 0.8s

[14:33:45] Frontend changed → rebuilding...
   ⚡ Rebuilt in 1.2s
```

## Architecture

### File Watcher
- Uses `notify` crate for cross-platform file watching
- Watches: `src/`, `frontend/`, `static/`, config files
- Recursive watching with ignore patterns (`.git`, `target`)
- Event classification based on file path patterns

### Build Process
```rust
ChangeEvent::Backend => {
    build_backend()     // cargo build --bin iron-app
    start_server()      // Kill old process, spawn new
}

ChangeEvent::Frontend => {
    build_frontend()    // cargo leptos build
    // Server keeps running
}

ChangeEvent::Assets => {
    copy_assets()       // cp static/* dist/
}

ChangeEvent::Config => {
    build_backend()
    build_frontend()
    start_server()
}
```

### Server Management
- **Process Control**: Spawn backend as child process
- **Graceful Shutdown**: SIGTERM on Unix, kill on Windows
- **Port Detection**: Check if port is already in use
- **Ctrl+C Handling**: Clean shutdown on interrupt signal
- **Process Cleanup**: Kill server on drop (RAII pattern)

### Performance Optimizations

1. **Incremental Compilation**
   - `CARGO_INCREMENTAL=1` env var
   - Reuses previous compilation artifacts
   - ~60% faster rebuilds for small changes

2. **Debouncing**
   - 500ms window to ignore rapid changes
   - Prevents rebuild storms during batch edits
   - Tracks last build timestamp

3. **Smart Rebuilds**
   - Frontend changes don't restart backend
   - Asset changes don't trigger compilation
   - Config changes trigger full rebuild

4. **Parallel Execution**
   - Independent operations run concurrently
   - File watching in separate thread
   - Async server management with Tokio

## Environment Variables

Set by dev command:
- `IRON_PORT` - Server port
- `IRON_ENV=development` - Environment mode
- `CARGO_INCREMENTAL=1` - Enable incremental compilation
- `RUST_LOG=info` - Logging level

## Error Handling

### Build Failures
- Display stderr prominently with red color
- Show file:line information when available
- Keep server running on frontend build failures
- Restart server only after successful backend builds

### File System Errors
- Permission denied → clear error message
- Path not found → validate project directory
- Watch errors → graceful degradation

### Process Management
- Server spawn failure → retry logic
- Port in use → clear error message
- Process kill failure → force kill fallback

## Testing

```bash
# Run tests
cargo test -p iron-cli --lib commands::dev

# Test file change classification
cargo test test_classify_change

# Integration test (requires Iron project)
cd examples/hello-world
cargo run -p iron-cli -- dev --port 3001
```

## Implementation Details

### Key Files
- `iron-cli/src/commands/dev.rs` (421 lines)
- `iron-cli/src/main.rs` (updated with dev subcommand)
- `iron-cli/Cargo.toml` (dependencies added)

### Dependencies Added
```toml
tokio-tungstenite = "0.21"  # WebSocket for future LiveReload
console = "0.15"             # Terminal colors and styling
futures = "0.3"              # Async utilities
tracing = "0.1"              # Structured logging
tracing-subscriber = "0.3"   # Logging setup
chrono = "0.4"               # Timestamps
```

### Code Organization
```
DevServer struct
├── new() - Initialize server state
├── initial_build() - First build with progress
├── build_backend() - Cargo build backend
├── build_frontend() - Cargo leptos build
├── start_server() - Spawn backend process
├── kill_server() - Stop backend process
├── handle_change() - Process file changes
└── copy_assets() - Copy static files

Helper functions
├── create_spinner() - Progress indicator
├── classify_change() - Determine change type
└── start_dev_server_with_options() - Main entry point
```

## Troubleshooting

### Port Already in Use
```bash
# Find process using port
lsof -i :3000  # Unix
netstat -ano | findstr :3000  # Windows

# Use different port
iron dev --port 8080
```

### Slow Rebuilds
```bash
# Check if incremental compilation is enabled
echo $CARGO_INCREMENTAL  # Should be 1

# Clear cargo cache if corrupted
cargo clean
```

### Server Not Starting
```bash
# Check for compilation errors
cargo build --bin iron-app

# Verify you're in an Iron project
ls Cargo.toml iron.toml
```

### Hot Reload Not Working
- Verify file watcher is active (should see "Watching for changes...")
- Check file paths match watch patterns
- Ensure changes are saved to disk
- Try manual restart with Ctrl+C and re-run

## Future Enhancements

- [ ] LiveReload WebSocket server for browser auto-refresh
- [ ] CSS/asset hot reload without full page reload
- [ ] Build error overlay in browser
- [ ] Performance metrics dashboard
- [ ] Multi-project workspace support
- [ ] Custom watch paths configuration
- [ ] Build cache statistics
- [ ] Notification system for build completion
