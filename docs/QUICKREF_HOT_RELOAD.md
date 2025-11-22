# Hot Reload Quick Reference

## Module: `iron_core::hot_reload`

### Quick Start

```rust
use iron_core::hot_reload::FileWatcherBuilder;
use std::time::Duration;

let watcher = FileWatcherBuilder::new("./src")
    .watch_patterns(&["*.rs", "*.toml"])
    .ignore_patterns(&["target"])
    .build()?;

for event in watcher.events() {
    println!("{:?}", event.path());
}
```

## Core Types

### `FileWatcherBuilder`
```rust
FileWatcherBuilder::new(path)
    .watch_patterns(&["*.rs", "*.toml", "*.css"])
    .ignore_patterns(&["target", ".git"])
    .debounce_duration(Duration::from_millis(200))
    .flush_interval(Duration::from_millis(100))
    .build()
```

### `FileChangeEvent`
```rust
// Event constructors
FileChangeEvent::modified(path)
FileChangeEvent::created(path)
FileChangeEvent::deleted(path)
FileChangeEvent::renamed(from, to)

// Event predicates
event.is_modified()
event.is_created()
event.is_deleted()
event.is_renamed()

// Event data
event.path()           // &PathBuf
event.timestamp()      // SystemTime
event.change_type()    // &ChangeType
```

### `FileFilter`
```rust
// Default filter (*.rs, *.toml, *.css, *.js)
FileFilter::default()

// Custom filter
FileFilter::new()
    .watch_patterns(&["*.rs"])
    .ignore_patterns(&["target"])

// Check if path should be watched
filter.should_watch(&path)  // bool
filter.should_ignore(&path) // bool
```

### `Debouncer`
```rust
let mut debouncer = Debouncer::new(Duration::from_millis(200));

// Add event (returns Some(old) if debounce window expired)
debouncer.add_event(event)

// Flush expired events
let events = debouncer.flush_expired()

// Flush all events immediately
let all = debouncer.flush_all()

// Clear pending events
debouncer.clear()
```

## Error Handling

```rust
use iron_core::hot_reload::WatchError;

match watcher.build() {
    Ok(w) => { /* use watcher */ }
    Err(WatchError::InvalidPath(msg)) => { /* path error */ }
    Err(WatchError::PermissionDenied(msg)) => { /* access error */ }
    Err(WatchError::InitError(msg)) => { /* init failed */ }
    Err(e) => { /* other error */ }
}
```

## Common Patterns

### Basic File Watching
```rust
let watcher = FileWatcherBuilder::new("./src")
    .watch_patterns(&["*.rs"])
    .build()?;

for event in watcher.events() {
    if event.is_modified() {
        rebuild()?;
    }
}
```

### With Timeout
```rust
use std::sync::mpsc::RecvTimeoutError;

loop {
    match watcher.recv_timeout(Duration::from_secs(1)) {
        Ok(event) => handle_event(event),
        Err(RecvTimeoutError::Timeout) => check_shutdown(),
        Err(RecvTimeoutError::Disconnected) => break,
    }
}
```

### Multiple File Types
```rust
let watcher = FileWatcherBuilder::new("./")
    .watch_patterns(&["*.rs", "*.toml", "*.css", "*.js", "*.html"])
    .ignore_patterns(&["target", ".git", "node_modules"])
    .build()?;
```

### Custom Debouncing
```rust
let watcher = FileWatcherBuilder::new("./src")
    .debounce_duration(Duration::from_millis(500))  // Longer debounce
    .flush_interval(Duration::from_millis(250))     // Slower flushing
    .build()?;
```

## Default Patterns

**Watch Patterns:**
- `*.rs` - Rust source files
- `*.toml` - Configuration files
- `*.css` - Stylesheets
- `*.js` - JavaScript files
- `*.html` - HTML templates

**Ignore Patterns:**
- `target` - Build output
- `.git` - Version control
- `node_modules` - JS dependencies
- `.cargo` - Cargo cache
- `dist` - Distribution builds
- `build` - Build artifacts

## Performance Tuning

### Fast Response (more CPU)
```rust
.debounce_duration(Duration::from_millis(100))
.flush_interval(Duration::from_millis(50))
```

### Balanced (default)
```rust
.debounce_duration(Duration::from_millis(200))
.flush_interval(Duration::from_millis(100))
```

### Low CPU (slower response)
```rust
.debounce_duration(Duration::from_millis(500))
.flush_interval(Duration::from_millis(250))
```

## Testing

```bash
# Run all hot reload tests
cargo test -p iron-core --test hot_reload

# Run unit tests
cargo test -p iron-core --lib hot_reload

# Run example
cargo run --example hot_reload_demo
```

## Troubleshooting

**No events received:**
- Check path exists: `std::path::Path::new(path).exists()`
- Verify watch patterns match files: `filter.should_watch(&path)`
- Check not in ignore patterns: `!filter.should_ignore(&path)`

**Too many events:**
- Increase debounce window: `.debounce_duration(Duration::from_millis(500))`
- Add more ignore patterns: `.ignore_patterns(&["*.tmp", "*.swp"])`

**High CPU usage:**
- Reduce flush interval: `.flush_interval(Duration::from_millis(200))`
- Ignore more directories: `.ignore_patterns(&["target", "node_modules"])`

**Permission errors:**
- Check directory permissions: `ls -l`
- Run with appropriate user permissions
- Check SELinux/AppArmor policies

## Module Structure

```
iron_core::hot_reload
├── FileWatcher          - Main watcher
├── FileWatcherBuilder   - Builder pattern
├── WatchConfig          - Configuration
├── FileChangeEvent      - Event type
├── ChangeType           - Event enum
├── FileFilter           - Pattern filtering
├── Debouncer            - Event debouncing
└── WatchError           - Error types
```

## Examples Location

- Demo: `iron-core/examples/hot_reload_demo.rs`
- Tests: `iron-core/tests/hot_reload/mod.rs`
- Docs: `docs/HOT_RELOAD.md`
