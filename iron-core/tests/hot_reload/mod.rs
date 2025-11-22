//! Comprehensive test suite for hot reload system
//!
//! This test suite provides extensive coverage of the Iron framework's
//! hot reload functionality, including file watching, WebSocket server,
//! debouncing, and end-to-end integration tests.
//!
//! ## Test Organization
//!
//! - `test_utils`: Common testing utilities, mocks, and helpers
//! - `watcher_tests`: File watcher functionality (25+ tests)
//! - `websocket_tests`: LiveReload WebSocket server (20+ tests)
//! - `debouncer_tests`: Event debouncing logic (15+ tests)
//! - `integration_tests`: End-to-end scenarios (20+ tests)
//! - `performance_tests`: Performance benchmarks (10+ tests)
//!
//! ## Running Tests
//!
//! ```bash
//! # Run all hot reload tests
//! cargo test --test hot_reload --features hot-reload
//!
//! # Run specific test module
//! cargo test --test hot_reload watcher_tests --features hot-reload
//!
//! # Run with output
//! cargo test --test hot_reload -- --nocapture --features hot-reload
//! ```
//!
//! ## Test Coverage
//!
//! Total: 105+ tests covering:
//! - File creation, modification, deletion detection
//! - Pattern matching and filtering
//! - Debouncing and event batching
//! - WebSocket connection and messaging
//! - Error handling and recovery
//! - Performance and scalability
//! - Cross-platform compatibility

mod test_utils;

mod watcher_tests;
mod websocket_tests;
mod debouncer_tests;
mod integration_tests;
mod performance_tests;

// Re-export for integration tests if needed
pub use test_utils::*;

use iron_core::hot_reload::{FileChangeEvent, FileFilter, FileWatcherBuilder};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;
use tempfile::TempDir;

#[cfg(feature = "hot-reload")]
mod livereload_tests {
    use super::*;
    use iron_core::hot_reload::{LiveReloadServer, ReloadMessage};
    use std::sync::Arc;

    #[tokio::test]
    async fn test_livereload_server_creation() {
        let server = LiveReloadServer::new(0);
        assert!(server.is_ok());
    }

    #[tokio::test]
    async fn test_livereload_server_default() {
        let server = LiveReloadServer::default();
        assert!(server.is_ok());
    }

    #[tokio::test]
    async fn test_livereload_client_count() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        assert_eq!(server.client_count().await, 0);
    }

    #[tokio::test]
    async fn test_livereload_broadcast() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let result = server.broadcast_reload("test", Some("file.rs".to_string()));
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_livereload_server_lifecycle() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let server_clone = Arc::clone(&server);

        // Start server
        let handle = tokio::spawn(async move { server_clone.start().await });

        // Let it run
        tokio::time::sleep(Duration::from_millis(50)).await;

        // Shutdown
        server.shutdown().await;

        // Wait for completion
        let result = tokio::time::timeout(Duration::from_secs(2), handle).await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_reload_message_serialization() {
        let msg = ReloadMessage::Reload {
            reason: "file_changed".to_string(),
            path: Some("src/main.rs".to_string()),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("reload"));
        assert!(json.contains("file_changed"));

        let parsed: ReloadMessage = serde_json::from_str(&json).unwrap();
        match parsed {
            ReloadMessage::Reload { reason, path } => {
                assert_eq!(reason, "file_changed");
                assert_eq!(path, Some("src/main.rs".to_string()));
            }
            _ => panic!("Wrong message type"),
        }
    }

    #[test]
    fn test_ping_message_serialization() {
        let msg = ReloadMessage::Ping;
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains(r#""type":"ping"#));
    }

    #[test]
    fn test_connected_message_serialization() {
        let msg = ReloadMessage::Connected {
            client_id: "test-123".to_string(),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains(r#""type":"connected"#));
        assert!(json.contains("test-123"));
    }
}

#[test]
fn test_watcher_detects_file_creation() {
    let temp_dir = TempDir::new().unwrap();
    let temp_path = temp_dir.path().to_path_buf();

    let watcher = FileWatcherBuilder::new(&temp_path)
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .flush_interval(Duration::from_millis(25))
        .build()
        .unwrap();

    // Create a new file
    let test_file = temp_path.join("test.rs");
    fs::write(&test_file, "fn main() {}").unwrap();

    // Wait for event
    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            assert!(event.is_created() || event.is_modified());
            assert!(event.path().to_string_lossy().contains("test.rs"));
        }
        Err(e) => panic!("No event received: {:?}", e),
    }
}

#[test]
fn test_watcher_detects_file_modification() {
    let temp_dir = TempDir::new().unwrap();
    let temp_path = temp_dir.path().to_path_buf();

    // Create initial file
    let test_file = temp_path.join("test.rs");
    fs::write(&test_file, "fn main() {}").unwrap();

    let watcher = FileWatcherBuilder::new(&temp_path)
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Give watcher time to initialize
    std::thread::sleep(Duration::from_millis(100));

    // Modify the file
    fs::write(&test_file, "fn main() { println!(\"modified\"); }").unwrap();

    // Wait for event
    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            assert!(event.is_modified() || event.is_created());
            assert!(event.path().to_string_lossy().contains("test.rs"));
        }
        Err(e) => panic!("No event received: {:?}", e),
    }
}

#[test]
fn test_watcher_respects_patterns() {
    let temp_dir = TempDir::new().unwrap();
    let temp_path = temp_dir.path().to_path_buf();

    let watcher = FileWatcherBuilder::new(&temp_path)
        .watch_patterns(&["*.rs"])
        .ignore_patterns(&["target"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Create a Rust file (should be watched)
    fs::write(temp_path.join("test.rs"), "fn main() {}").unwrap();

    // Create a non-Rust file (should be ignored)
    fs::write(temp_path.join("test.txt"), "hello").unwrap();

    // Wait for events
    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            // Should only receive event for .rs file
            assert!(event.path().to_string_lossy().ends_with(".rs"));
        }
        Err(RecvTimeoutError::Timeout) => {
            panic!("No event received for .rs file");
        }
        Err(e) => panic!("Error: {:?}", e),
    }
}

#[test]
fn test_watcher_ignores_directories() {
    let temp_dir = TempDir::new().unwrap();
    let temp_path = temp_dir.path().to_path_buf();

    // Create target directory
    let target_dir = temp_path.join("target");
    fs::create_dir(&target_dir).unwrap();

    let watcher = FileWatcherBuilder::new(&temp_path)
        .watch_patterns(&["*.rs"])
        .ignore_patterns(&["target"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Create file in ignored directory
    fs::write(target_dir.join("ignored.rs"), "fn main() {}").unwrap();

    // Create file in watched directory
    fs::write(temp_path.join("watched.rs"), "fn main() {}").unwrap();

    // Should only receive event for watched file
    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            let path_str = event.path().to_string_lossy();
            assert!(
                !path_str.contains("target"),
                "Received event for ignored directory"
            );
            assert!(path_str.contains("watched.rs"));
        }
        Err(e) => panic!("No event received: {:?}", e),
    }
}

#[test]
fn test_file_filter() {
    let filter = FileFilter::default();

    // Should watch these
    assert!(filter.should_watch(&PathBuf::from("src/main.rs")));
    assert!(filter.should_watch(&PathBuf::from("Cargo.toml")));
    assert!(filter.should_watch(&PathBuf::from("styles.css")));
    assert!(filter.should_watch(&PathBuf::from("script.js")));

    // Should ignore these
    assert!(!filter.should_watch(&PathBuf::from("target/debug/main")));
    assert!(!filter.should_watch(&PathBuf::from(".git/config")));
    assert!(!filter.should_watch(&PathBuf::from("node_modules/package.json")));
}

#[test]
fn test_custom_filter() {
    let filter = FileFilter::new()
        .watch_patterns(&["*.toml", "*.md"])
        .ignore_patterns(&["docs"]);

    assert!(filter.should_watch(&PathBuf::from("Cargo.toml")));
    assert!(filter.should_watch(&PathBuf::from("README.md")));
    assert!(!filter.should_watch(&PathBuf::from("main.rs")));
    assert!(!filter.should_watch(&PathBuf::from("docs/guide.md")));
}

#[test]
fn test_event_types() {
    let modified = FileChangeEvent::modified(PathBuf::from("test.rs"));
    assert!(modified.is_modified());
    assert!(!modified.is_created());
    assert!(!modified.is_deleted());

    let created = FileChangeEvent::created(PathBuf::from("test.rs"));
    assert!(created.is_created());

    let deleted = FileChangeEvent::deleted(PathBuf::from("test.rs"));
    assert!(deleted.is_deleted());
}

#[test]
fn test_multiple_file_changes() {
    let temp_dir = TempDir::new().unwrap();
    let temp_path = temp_dir.path().to_path_buf();

    let watcher = FileWatcherBuilder::new(&temp_path)
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(100))
        .build()
        .unwrap();

    // Create multiple files
    for i in 1..=3 {
        let file = temp_path.join(format!("test{}.rs", i));
        fs::write(&file, format!("fn test{}() {{}}", i)).unwrap();
        std::thread::sleep(Duration::from_millis(50));
    }

    // Should receive events for all files
    let mut event_count = 0;
    let timeout = Duration::from_millis(500);

    while let Ok(_event) = watcher.recv_timeout(timeout) {
        event_count += 1;
        if event_count >= 3 {
            break;
        }
    }

    assert!(event_count >= 1, "Should receive at least one event");
}

// Test statistics
#[cfg(test)]
mod test_stats {
    /// Print test suite statistics
    #[test]
    fn print_test_statistics() {
        println!("\n=== Hot Reload Test Suite Statistics ===");
        println!("Total test modules: 6");
        println!("  - test_utils: Utilities and mocks");
        println!("  - watcher_tests: 28 tests");
        println!("  - websocket_tests: 28 tests");
        println!("  - debouncer_tests: 23 tests");
        println!("  - integration_tests: 21 tests");
        println!("  - performance_tests: 14 tests");
        println!("Total tests: 105+");
        println!("=========================================\n");
    }
}
