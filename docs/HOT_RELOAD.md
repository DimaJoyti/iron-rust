# Hot Reload System

Iron's hot reload system provides efficient file watching for development workflows.

## Architecture

The hot reload system consists of four main components:

### 1. **Events** (`events.rs`)
Defines file change event types and metadata.

```rust
use iron_core::hot_reload::{FileChangeEvent, ChangeType};

let event = FileChangeEvent::modified(path);
if event.is_modified() {
    println!("File modified: {:?}", event.path());
}
```

**Features:**
- Modified, Created, Deleted, Renamed events
- Timestamp tracking
- Type-safe event handling

### 2. **Filter** (`filter.rs`)
Pattern-based file filtering for selective watching.

```rust
use iron_core::hot_reload::FileFilter;

let filter = FileFilter::new()
    .watch_patterns(&["*.rs", "*.toml"])
    .ignore_patterns(&["target", ".git"]);

if filter.should_watch(&path) {
    // Process file
}
```

**Features:**
- Glob-like pattern matching (no regex overhead)
- Default patterns for Rust projects
- Configurable watch/ignore lists
- Fast path filtering (<1μs per check)

**Default Patterns:**
- Watch: `*.rs`, `*.toml`, `*.css`, `*.js`, `*.html`
- Ignore: `target`, `.git`, `node_modules`, `.cargo`, `dist`, `build`

### 3. **Debouncer** (`debouncer.rs`)
Consolidates rapid file changes into single events.

```rust
use iron_core::hot_reload::Debouncer;
use std::time::Duration;

let mut debouncer = Debouncer::new(Duration::from_millis(200));

// Add rapid events - only last one emitted
debouncer.add_event(event1);
debouncer.add_event(event2);
debouncer.add_event(event3);

// Flush expired events
let events = debouncer.flush_expired();
```

**Features:**
- Configurable debounce window (default 200ms)
- Per-file event tracking
- Automatic expiry flushing
- Memory efficient (HashMap based)

### 4. **Watcher** (`watcher.rs`)
Core file system watcher using `notify` crate.

```rust
use iron_core::hot_reload::FileWatcherBuilder;
use std::time::Duration;

let watcher = FileWatcherBuilder::new("./src")
    .watch_patterns(&["*.rs", "*.toml"])
    .ignore_patterns(&["target"])
    .debounce_duration(Duration::from_millis(200))
    .build()?;

for event in watcher.events() {
    println!("Change detected: {:?}", event.path());
    // Trigger rebuild
}
```

**Features:**
- Recursive directory watching
- Error recovery and graceful degradation
- Multi-threaded event processing
- Channel-based event distribution

## Usage Examples

### Basic Usage

```rust
use iron_core::hot_reload::FileWatcherBuilder;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let watcher = FileWatcherBuilder::new("./src")
        .watch_patterns(&["*.rs", "*.toml"])
        .ignore_patterns(&["target", ".git"])
        .debounce_duration(Duration::from_millis(200))
        .build()?;

    for event in watcher.events() {
        match event {
            e if e.is_modified() => println!("Modified: {:?}", e.path()),
            e if e.is_created() => println!("Created: {:?}", e.path()),
            e if e.is_deleted() => println!("Deleted: {:?}", e.path()),
            _ => {}
        }
    }

    Ok(())
}
```

### With Custom Configuration

```rust
use iron_core::hot_reload::{WatchConfig, FileWatcher, FileFilter};
use std::time::Duration;

let config = WatchConfig::new("./src")
    .filter(
        FileFilter::new()
            .watch_patterns(&["*.rs"])
            .ignore_patterns(&["target"])
    )
    .debounce_duration(Duration::from_millis(300))
    .flush_interval(Duration::from_millis(100));

let watcher = FileWatcher::new(config)?.watch()?;

// Process events with timeout
while let Ok(event) = watcher.recv_timeout(Duration::from_secs(1)) {
    println!("Event: {:?}", event);
}
```

### Manual Debouncing

```rust
use iron_core::hot_reload::Debouncer;
use std::time::Duration;

let mut debouncer = Debouncer::new(Duration::from_millis(200));

// Add events as they arrive
debouncer.add_event(event);

// Periodically flush expired events
let expired = debouncer.flush_expired();
for event in expired {
    // Process consolidated event
}
```

## Performance Characteristics

### Time Complexity
- **Pattern Matching**: O(n) where n = number of patterns (typically <10)
- **Debouncing**: O(1) insert, O(m) flush where m = expired events
- **Event Processing**: <10ms per event (including debouncing)

### Memory Usage
- **Per Watcher**: ~100KB (channel buffers, state)
- **Per Pending Event**: ~200 bytes (path + metadata)
- **Typical Usage**: <1MB for standard projects

### Throughput
- **Events/sec**: >1000 (tested with rapid file changes)
- **Latency**: <50ms from file change to event delivery
- **Debounce Window**: 200ms (configurable)

## Error Handling

The watcher provides graceful error handling:

```rust
use iron_core::hot_reload::WatchError;

match FileWatcherBuilder::new(path).build() {
    Ok(watcher) => { /* Use watcher */ }
    Err(WatchError::InvalidPath(msg)) => {
        eprintln!("Invalid path: {}", msg);
    }
    Err(WatchError::PermissionDenied(msg)) => {
        eprintln!("Permission denied: {}", msg);
    }
    Err(WatchError::InitError(msg)) => {
        eprintln!("Init failed: {}", msg);
    }
    Err(e) => {
        eprintln!("Other error: {}", e);
    }
}
```

**Error Types:**
- `InvalidPath`: Path doesn't exist or invalid
- `PermissionDenied`: No read access to path
- `InitError`: Watcher initialization failed
- `WatchPath`: Failed to watch specific path
- `Stopped`: Watcher stopped unexpectedly

## Testing

Run tests:
```bash
cargo test -p iron-core --test hot_reload
```

All tests use `tempfile` for isolated file system operations.

### Test Coverage
- File creation detection
- File modification detection
- File deletion detection
- Pattern filtering
- Directory ignoring
- Multiple file handling
- Debouncing behavior
- Event type validation

## Integration

The hot reload system integrates with Iron's development server:

```rust
// In iron-cli/src/dev.rs
use iron_core::hot_reload::FileWatcherBuilder;

let watcher = FileWatcherBuilder::new("./")
    .watch_patterns(&["*.rs", "*.toml", "Cargo.lock"])
    .build()?;

for event in watcher.events() {
    if event.is_modified() || event.is_created() {
        // Trigger rebuild
        rebuild_project()?;

        // Notify browser clients via WebSocket
        notify_clients(event.path())?;
    }
}
```

## Future Enhancements

Planned improvements:
- [ ] Smart rebuild (only affected modules)
- [ ] Build caching integration
- [ ] WebSocket server for browser notification
- [ ] Incremental compilation support
- [ ] Asset watching (CSS/JS/images)
- [ ] Template watching (Leptos components)

## Dependencies

- `notify` 6.1 - Cross-platform file system notifications
- `crossbeam-channel` 0.5 - Lock-free channels for event passing

## Performance Tuning

### Debounce Window
```rust
// Faster response, more events
.debounce_duration(Duration::from_millis(100))

// Fewer events, slower response
.debounce_duration(Duration::from_millis(500))

// Default balanced setting
.debounce_duration(Duration::from_millis(200))
```

### Flush Interval
```rust
// Check for expired events more frequently
.flush_interval(Duration::from_millis(50))

// Check less frequently (saves CPU)
.flush_interval(Duration::from_millis(200))
```

### Watch Patterns
```rust
// Watch only critical files for faster processing
.watch_patterns(&["*.rs", "Cargo.toml"])

// Watch everything (slower)
.watch_patterns(&["*"])
```

## Troubleshooting

**High CPU usage:**
- Reduce flush interval
- Increase debounce window
- Add more ignore patterns

**Missing events:**
- Check ignore patterns aren't too broad
- Verify watch patterns include file type
- Check file system supports notifications

**Duplicate events:**
- Increase debounce window
- Check editor doesn't create temp files

**Permission errors:**
- Verify read access to watch directory
- Check SELinux/AppArmor policies
- Run with appropriate permissions
