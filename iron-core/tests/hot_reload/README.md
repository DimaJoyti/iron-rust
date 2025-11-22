# Hot Reload Test Suite

Comprehensive test coverage for Iron framework's hot reload system (Phase 5).

## Overview

This test suite provides 105+ tests covering all aspects of the hot reload system, including:

- File system watching and event detection
- WebSocket server for browser communication
- Event debouncing and batching
- End-to-end integration scenarios
- Performance benchmarking

## Test Organization

```
tests/hot_reload/
├── mod.rs                    # Test module organization (15 tests)
├── test_utils.rs             # Testing utilities and mocks
├── watcher_tests.rs          # File watcher tests (28 tests)
├── websocket_tests.rs        # WebSocket server tests (28 tests)
├── debouncer_tests.rs        # Debouncing tests (23 tests)
├── integration_tests.rs      # E2E integration tests (21 tests)
├── performance_tests.rs      # Performance benchmarks (14 tests)
└── README.md                 # This file
```

## Running Tests

### Run all hot reload tests

```bash
cargo test --test hot_reload --features hot-reload
```

### Run specific test module

```bash
# Watcher tests only
cargo test --test hot_reload watcher_tests --features hot-reload

# WebSocket tests only
cargo test --test hot_reload websocket_tests --features hot-reload

# Performance tests only
cargo test --test hot_reload performance_tests --features hot-reload
```

### Run with output

```bash
cargo test --test hot_reload -- --nocapture --features hot-reload
```

### Run specific test

```bash
cargo test --test hot_reload test_watcher_detects_file_creation --features hot-reload
```

## Test Categories

### 1. File Watcher Tests (28 tests)

**Coverage:**
- File creation, modification, deletion detection
- File rename detection
- Directory watching (recursive)
- Pattern matching (watch/ignore patterns)
- Debouncing behavior
- Error handling
- Multiple simultaneous changes
- Symlink handling (Unix)
- Large file changes
- Binary file changes
- Rapid successive changes
- Cross-platform compatibility

**Key tests:**
- `test_watcher_creation`
- `test_watcher_detects_file_creation`
- `test_watcher_detects_file_modification`
- `test_watcher_detects_file_deletion`
- `test_watcher_detects_file_rename`
- `test_watcher_recursive_watching`
- `test_watcher_respects_watch_patterns`
- `test_watcher_handles_rapid_changes`
- `test_watcher_large_file_changes`

### 2. WebSocket Tests (28 tests)

**Coverage:**
- Server creation and lifecycle
- Client connection/disconnection
- Message broadcasting
- Multiple client handling
- Ping/pong heartbeat
- Message serialization/deserialization
- Error handling
- Connection timeout
- Rapid broadcast handling

**Key tests:**
- `test_server_creation`
- `test_server_start_and_stop`
- `test_broadcast_reload_no_clients`
- `test_reload_message_serialization`
- `test_server_handles_rapid_broadcasts`
- `test_message_types_roundtrip`

### 3. Debouncer Tests (23 tests)

**Coverage:**
- Basic debouncing
- Multiple rapid events for same file
- Multiple different files
- Window expiry
- Flush operations
- Event replacement
- Concurrent operations
- High-frequency updates

**Key tests:**
- `test_debouncer_creation`
- `test_debouncer_rapid_events_same_file`
- `test_debouncer_window_expiry`
- `test_debouncer_flush_expired`
- `test_debouncer_concurrent_operations`
- `test_debouncer_high_frequency_updates`

### 4. Integration Tests (21 tests)

**Coverage:**
- Full hot reload lifecycle
- Nested directory structures
- Batch file changes
- Error recovery
- Complex filter patterns
- Stability under load
- Real development workflows
- LiveReload server integration

**Key tests:**
- `test_full_watcher_lifecycle`
- `test_watcher_with_nested_structure`
- `test_watcher_handles_batch_changes`
- `test_watcher_recovery_after_errors`
- `test_watcher_stability_under_load`
- `test_complete_development_workflow`
- `test_end_to_end_hot_reload_flow`

### 5. Performance Tests (14 tests)

**Coverage:**
- File change detection latency (<500ms)
- Debouncer throughput (10,000+ ops/sec)
- Multiple file handling
- Rapid change processing
- Large file performance (1MB files)
- Deep nesting (10 levels)
- Concurrent operations
- Memory efficiency
- Filter performance (10,000+ checks/sec)
- WebSocket broadcast latency (<10ms)

**Key tests:**
- `test_file_change_detection_latency`
- `test_debouncer_performance`
- `test_multiple_file_handling_performance`
- `test_rapid_change_handling`
- `test_large_file_change_performance`
- `test_broadcast_latency`

## Test Utilities

### TempFileSystem

Helper for creating temporary test environments:

```rust
let fs = TempFileSystem::new();
fs.create_file("test.rs", "fn main() {}");
fs.modify_file("test.rs", "// modified");
fs.delete_file("test.rs");
```

### EventCollector

Helper for collecting and verifying events:

```rust
let collector = EventCollector::new();
collector.add(event);
collector.wait_for_events(3, Duration::from_secs(1));
assert_eq!(collector.count(), 3);
```

### MockWebSocketClient (feature = "hot-reload")

Mock client for testing WebSocket server:

```rust
let mut client = MockWebSocketClient::connect("ws://localhost:3001").await?;
client.send(ReloadMessage::Ping).await?;
let msg = client.recv().await?;
```

## CI/CD Integration

Tests are automatically run in GitHub Actions:

- `.github/workflows/hot-reload-tests.yml`
- Runs on: Linux, macOS, Windows
- Rust versions: stable, nightly
- Includes coverage reporting

## Quality Standards

All tests must meet these standards:

- ✅ Pass consistently (no flakiness)
- ✅ Fast execution (<30s total)
- ✅ Isolated (no shared state)
- ✅ Clear descriptive names
- ✅ Comprehensive edge case coverage
- ✅ Cross-platform compatible
- ✅ Proper cleanup (no temp file leaks)

## Coverage Goals

- **Code coverage**: >85%
- **Line coverage**: >90%
- **Branch coverage**: >80%

## Troubleshooting

### Tests timing out

If tests timeout, try increasing timeout durations:

```rust
watcher.recv_timeout(Duration::from_secs(5)) // instead of 2
```

### File system events not detected

- Check OS-specific file system watchers (notify crate)
- Ensure sufficient sleep time between operations
- Verify file permissions

### WebSocket tests failing

- Ensure `hot-reload` feature is enabled
- Check for port conflicts (tests use port 0 for auto-assignment)
- Verify tokio runtime is running

### Performance tests failing

- Performance can vary by system
- Consider adjusting thresholds for CI environments
- Check system load during test runs

## Adding New Tests

When adding new tests:

1. Place in appropriate module (`watcher_tests.rs`, etc.)
2. Use test utilities from `test_utils.rs`
3. Follow naming convention: `test_<module>_<functionality>`
4. Add documentation comments
5. Ensure cleanup (use TempFileSystem)
6. Update this README with new coverage

Example:

```rust
#[test]
fn test_watcher_new_feature() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .build()
        .unwrap();

    // Test logic here

    // Cleanup is automatic (TempFileSystem drops)
}
```

## Performance Benchmarks

Expected performance on modern hardware:

- File change detection: <50ms
- WebSocket broadcast: <10ms
- Debouncer throughput: >10,000 ops/sec
- Filter checks: >100,000 checks/sec
- Multiple file handling: 50 files in <2s

## Dependencies

Test-specific dependencies:

- `tempfile`: Temporary file system
- `tokio-test`: Async test utilities
- `assert_matches`: Pattern matching assertions (optional)

## License

MIT License - See LICENSE-MIT file

## Contributing

When contributing tests:

1. Ensure all tests pass locally
2. Run with `--features hot-reload`
3. Check for test isolation
4. Add documentation
5. Update README if needed
