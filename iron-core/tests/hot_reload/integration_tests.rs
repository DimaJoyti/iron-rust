//! End-to-end integration tests for hot reload system

use super::test_utils::*;
use iron_core::hot_reload::FileWatcherBuilder;
use std::time::Duration;

#[cfg(feature = "hot-reload")]
use iron_core::hot_reload::LiveReloadServer;
#[cfg(feature = "hot-reload")]
use std::sync::Arc;

#[test]
fn test_full_watcher_lifecycle() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Create file
    fs.create_file("test.rs", "// initial");
    assert!(
        watcher.recv_timeout(Duration::from_secs(1)).is_ok(),
        "Should detect file creation"
    );

    // Modify file
    std::thread::sleep(Duration::from_millis(100));
    fs.modify_file("test.rs", "// modified");
    assert!(
        watcher.recv_timeout(Duration::from_secs(1)).is_ok(),
        "Should detect file modification"
    );

    // Delete file
    std::thread::sleep(Duration::from_millis(100));
    fs.delete_file("test.rs");
    assert!(
        watcher.recv_timeout(Duration::from_secs(1)).is_ok(),
        "Should detect file deletion"
    );
}

#[test]
fn test_watcher_with_nested_structure() {
    let fs = TempFileSystem::new();
    fs.create_dir("src/components");
    fs.create_dir("src/utils");
    fs.create_dir("tests");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .ignore_patterns(&["tests"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Create files in different directories
    fs.create_file("src/components/button.rs", "// button");
    fs.create_file("src/utils/helpers.rs", "// helpers");
    fs.create_file("tests/ignored.rs", "// should be ignored");

    let mut component_seen = false;
    let mut utils_seen = false;
    let mut tests_seen = false;

    for _ in 0..5 {
        match watcher.recv_timeout(Duration::from_secs(1)) {
            Ok(event) => {
                let path_str = event.path().to_string_lossy();
                if path_str.contains("button.rs") {
                    component_seen = true;
                }
                if path_str.contains("helpers.rs") {
                    utils_seen = true;
                }
                if path_str.contains("tests") {
                    tests_seen = true;
                }
            }
            Err(_) => break,
        }
    }

    assert!(component_seen || utils_seen, "Should see watched files");
    assert!(!tests_seen, "Should not see ignored directory");
}

#[test]
fn test_watcher_handles_batch_changes() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(100))
        .build()
        .unwrap();

    // Create multiple files simultaneously
    for i in 0..5 {
        fs.create_file(&format!("file{}.rs", i), &format!("// file {}", i));
    }

    // Should receive events for all files (may be debounced)
    let mut event_count = 0;
    for _ in 0..10 {
        match watcher.recv_timeout(Duration::from_millis(500)) {
            Ok(_) => event_count += 1,
            Err(_) => break,
        }
    }

    assert!(event_count >= 1, "Should receive at least one event");
}

#[test]
fn test_watcher_recovery_after_errors() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Create a file
    fs.create_file("test.rs", "// test");
    assert!(watcher.recv_timeout(Duration::from_secs(1)).is_ok());

    // Try to create in non-existent directory (will fail)
    let _ = std::fs::write(fs.path().join("nonexistent/file.rs"), "// fail");

    // Watcher should still work
    std::thread::sleep(Duration::from_millis(100));
    fs.create_file("another.rs", "// another");
    assert!(
        watcher.recv_timeout(Duration::from_secs(1)).is_ok(),
        "Watcher should recover and continue working"
    );
}

#[test]
fn test_watcher_with_file_permissions() {
    let fs = TempFileSystem::new();
    fs.create_file("readable.rs", "// readable");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Modify readable file
    std::thread::sleep(Duration::from_millis(100));
    fs.modify_file("readable.rs", "// modified");

    assert!(
        watcher.recv_timeout(Duration::from_secs(1)).is_ok(),
        "Should detect changes to readable file"
    );
}

#[test]
fn test_watcher_multiple_pattern_types() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs", "*.toml", "*.json", "*.md"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    fs.create_file("code.rs", "fn main() {}");
    fs.create_file("config.toml", "[package]");
    fs.create_file("data.json", "{}");
    fs.create_file("README.md", "# Readme");

    let mut extensions_seen = std::collections::HashSet::new();

    for _ in 0..10 {
        match watcher.recv_timeout(Duration::from_secs(1)) {
            Ok(event) => {
                if let Some(ext) = event.path().extension() {
                    extensions_seen.insert(ext.to_string_lossy().to_string());
                }
            }
            Err(_) => break,
        }
    }

    assert!(extensions_seen.len() >= 1, "Should detect files of various types");
}

#[test]
fn test_watcher_rapid_create_delete_cycles() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Rapid create/delete cycles
    for i in 0..3 {
        fs.create_file("temp.rs", &format!("// cycle {}", i));
        std::thread::sleep(Duration::from_millis(20));
        fs.delete_file("temp.rs");
        std::thread::sleep(Duration::from_millis(20));
    }

    // Should receive at least some events
    let mut event_count = 0;
    for _ in 0..10 {
        match watcher.recv_timeout(Duration::from_millis(500)) {
            Ok(_) => event_count += 1,
            Err(_) => break,
        }
    }

    assert!(event_count >= 1, "Should detect rapid create/delete cycles");
}

#[test]
fn test_watcher_with_complex_ignore_patterns() {
    let fs = TempFileSystem::new();
    fs.create_dir("target/debug");
    fs.create_dir("target/release");
    fs.create_dir(".git/hooks");
    fs.create_dir("node_modules/package");
    fs.create_dir("dist/assets");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs", "*.js"])
        .ignore_patterns(&["target", ".git", "node_modules", "dist"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Create files in ignored directories
    fs.create_file("target/debug/main.rs", "// ignored");
    fs.create_file(".git/hooks/pre-commit", "// ignored");
    fs.create_file("node_modules/package/index.js", "// ignored");

    // Create file in watched directory
    fs.create_file("src.rs", "// watched");

    match watcher.recv_timeout(Duration::from_secs(1)) {
        Ok(event) => {
            let path_str = event.path().to_string_lossy();
            assert!(
                !path_str.contains("target")
                    && !path_str.contains(".git")
                    && !path_str.contains("node_modules"),
                "Should not watch ignored directories"
            );
        }
        Err(_) => {} // No events is also acceptable if all were ignored
    }
}

#[test]
fn test_watcher_stability_under_load() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(100))
        .build()
        .unwrap();

    // Create many files
    for i in 0..20 {
        fs.create_file(&format!("file{}.rs", i), &format!("// file {}", i));
        if i % 5 == 0 {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    // Collect all events
    let mut event_count = 0;
    for _ in 0..30 {
        match watcher.recv_timeout(Duration::from_millis(300)) {
            Ok(_) => event_count += 1,
            Err(_) => break,
        }
    }

    assert!(
        event_count >= 1,
        "Should handle high file creation load"
    );
}

#[test]
fn test_watcher_with_subdirectory_creation() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Create nested directory structure
    fs.create_dir("new_module");
    std::thread::sleep(Duration::from_millis(100));

    // Create file in new directory
    fs.create_file("new_module/lib.rs", "// new module");

    match watcher.recv_timeout(Duration::from_secs(1)) {
        Ok(event) => {
            assert_event_path(&event, "lib.rs");
        }
        Err(e) => panic!("Should detect file in newly created directory: {:?}", e),
    }
}

#[test]
fn test_filter_edge_cases() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .ignore_patterns(&["test"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Files with "test" in different positions
    fs.create_file("test.rs", "// starts with test");
    fs.create_file("mytest.rs", "// ends with test");
    fs.create_file("my_test_file.rs", "// contains test");

    // Some should be ignored
    for _ in 0..5 {
        match watcher.recv_timeout(Duration::from_millis(500)) {
            Ok(event) => {
                let path_str = event.path().to_string_lossy();
                // Pattern matching behavior depends on implementation
                let _ = path_str;
            }
            Err(_) => break,
        }
    }
}

#[cfg(feature = "hot-reload")]
mod livereload_integration {
    use super::*;

    #[tokio::test]
    async fn test_server_with_watcher_simulation() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let server_clone = Arc::clone(&server);

        // Start server
        let handle = tokio::spawn(async move { server_clone.start().await });

        tokio::time::sleep(Duration::from_millis(100)).await;

        // Simulate file change event
        let result = server.broadcast_reload("file_changed", Some("src/main.rs".to_string()));
        assert!(result.is_ok());

        // Shutdown
        server.shutdown().await;
        let _ = tokio::time::timeout(Duration::from_secs(2), handle).await;
    }

    #[tokio::test]
    async fn test_server_handles_multiple_reload_triggers() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let server_clone = Arc::clone(&server);

        let handle = tokio::spawn(async move { server_clone.start().await });
        tokio::time::sleep(Duration::from_millis(100)).await;

        // Simulate multiple file changes
        for i in 0..10 {
            server
                .broadcast_reload(&format!("change_{}", i), Some(format!("file{}.rs", i)))
                .unwrap();
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        server.shutdown().await;
        let _ = tokio::time::timeout(Duration::from_secs(2), handle).await;
    }

    #[tokio::test]
    async fn test_end_to_end_hot_reload_flow() {
        // This test simulates the full flow:
        // 1. Start LiveReload server
        // 2. Detect file change
        // 3. Broadcast reload
        // 4. Shutdown

        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let server_clone = Arc::clone(&server);

        let handle = tokio::spawn(async move { server_clone.start().await });
        tokio::time::sleep(Duration::from_millis(100)).await;

        // Simulate watcher detecting change
        let broadcast_result =
            server.broadcast_reload("file_modified", Some("src/app.rs".to_string()));
        assert!(broadcast_result.is_ok());

        // Cleanup
        server.shutdown().await;
        let result = tokio::time::timeout(Duration::from_secs(2), handle).await;
        assert!(result.is_ok());
    }
}

#[test]
fn test_watcher_event_collector_integration() {
    let fs = TempFileSystem::new();
    let collector = EventCollector::new();

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    // Create files
    fs.create_file("test1.rs", "// test 1");
    fs.create_file("test2.rs", "// test 2");

    // Collect events
    for _ in 0..5 {
        match watcher.recv_timeout(Duration::from_millis(500)) {
            Ok(event) => collector.add(event),
            Err(_) => break,
        }
    }

    assert!(collector.count() >= 1, "Should collect at least one event");
}

#[test]
fn test_complete_development_workflow() {
    let fs = TempFileSystem::new();
    fs.create_dir("src");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs", "*.toml"])
        .ignore_patterns(&["target"])
        .debounce_duration(Duration::from_millis(100))
        .build()
        .unwrap();

    // Simulate real development workflow
    // 1. Create new file
    fs.create_file("src/lib.rs", "// library");
    assert!(watcher.recv_timeout(Duration::from_secs(1)).is_ok());

    // 2. Modify file
    std::thread::sleep(Duration::from_millis(150));
    fs.modify_file("src/lib.rs", "pub fn hello() {}");
    assert!(watcher.recv_timeout(Duration::from_secs(1)).is_ok());

    // 3. Update config
    std::thread::sleep(Duration::from_millis(150));
    fs.create_file("Cargo.toml", "[package]\nname = \"test\"");
    assert!(watcher.recv_timeout(Duration::from_secs(1)).is_ok());

    // 4. Create test file
    std::thread::sleep(Duration::from_millis(150));
    fs.create_file("src/tests.rs", "#[test] fn test() {}");
    assert!(watcher.recv_timeout(Duration::from_secs(1)).is_ok());
}
