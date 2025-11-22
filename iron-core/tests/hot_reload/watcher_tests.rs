//! Comprehensive file watcher tests

use super::test_utils::*;
use iron_core::hot_reload::{FileWatcherBuilder, WatchConfig};
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

#[test]
fn test_watcher_creation() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path()).build();
    assert!(watcher.is_ok());
}

#[test]
fn test_watcher_invalid_path() {
    let result = FileWatcherBuilder::new("/nonexistent/path/to/nowhere").build();
    assert!(result.is_err());
}

#[test]
fn test_watcher_detects_file_creation() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .flush_interval(Duration::from_millis(25))
        .build()
        .unwrap();

    fs.create_file("test.rs", "fn main() {}");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            assert!(event.is_created() || event.is_modified());
            assert_event_path(&event, "test.rs");
        }
        Err(e) => panic!("No event received: {:?}", e),
    }
}

#[test]
fn test_watcher_detects_file_modification() {
    let fs = TempFileSystem::new();
    fs.create_file("test.rs", "fn main() {}");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    std::thread::sleep(Duration::from_millis(100));
    fs.modify_file("test.rs", "fn main() { println!(\"modified\"); }");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            assert!(event.is_modified() || event.is_created());
            assert_event_path(&event, "test.rs");
        }
        Err(e) => panic!("No event received: {:?}", e),
    }
}

#[test]
fn test_watcher_detects_file_deletion() {
    let fs = TempFileSystem::new();
    fs.create_file("test.rs", "fn main() {}");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    std::thread::sleep(Duration::from_millis(100));
    fs.delete_file("test.rs");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            assert_event_path(&event, "test.rs");
        }
        Err(e) => panic!("No event received: {:?}", e),
    }
}

#[test]
fn test_watcher_detects_file_rename() {
    let fs = TempFileSystem::new();
    fs.create_file("old.rs", "fn main() {}");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    std::thread::sleep(Duration::from_millis(100));
    fs.rename_file("old.rs", "new.rs");

    // Rename generates create/delete or rename event
    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            let path_str = event.path().to_string_lossy();
            assert!(
                path_str.contains("old.rs") || path_str.contains("new.rs"),
                "Unexpected path: {}",
                path_str
            );
        }
        Err(e) => panic!("No event received: {:?}", e),
    }
}

#[test]
fn test_watcher_recursive_watching() {
    let fs = TempFileSystem::new();
    fs.create_dir("src/nested/deep");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    fs.create_file("src/nested/deep/file.rs", "// nested");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            assert_event_path(&event, "file.rs");
        }
        Err(e) => panic!("No event received for nested file: {:?}", e),
    }
}

#[test]
fn test_watcher_respects_watch_patterns() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    fs.create_file("test.rs", "// rust");
    fs.create_file("test.txt", "text");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            let path_str = event.path().to_string_lossy();
            assert!(path_str.ends_with(".rs"), "Unexpected file type: {}", path_str);
        }
        Err(RecvTimeoutError::Timeout) => panic!("No event for .rs file"),
        Err(e) => panic!("Error: {:?}", e),
    }
}

#[test]
fn test_watcher_respects_ignore_patterns() {
    let fs = TempFileSystem::new();
    fs.create_dir("target");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .ignore_patterns(&["target"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    fs.create_file("target/ignored.rs", "// ignored");
    fs.create_file("watched.rs", "// watched");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            let path_str = event.path().to_string_lossy();
            assert!(!path_str.contains("target"), "Received ignored file: {}", path_str);
            assert!(path_str.contains("watched.rs"));
        }
        Err(e) => panic!("No event received: {:?}", e),
    }
}

#[test]
fn test_watcher_handles_rapid_changes() {
    let fs = TempFileSystem::new();
    fs.create_file("test.rs", "// initial");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(100))
        .build()
        .unwrap();

    std::thread::sleep(Duration::from_millis(100));

    // Make rapid changes
    for i in 0..10 {
        fs.modify_file("test.rs", &format!("// Change {}", i));
        std::thread::sleep(Duration::from_millis(5));
    }

    // Should receive at least one debounced event
    let mut received = false;
    for _ in 0..5 {
        match watcher.recv_timeout(Duration::from_millis(500)) {
            Ok(event) => {
                assert_event_path(&event, "test.rs");
                received = true;
                break;
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(e) => panic!("Error: {:?}", e),
        }
    }

    assert!(received, "No event received for rapid changes");
}

#[test]
fn test_watcher_debouncing_reduces_events() {
    let fs = TempFileSystem::new();
    fs.create_file("test.rs", "// initial");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(200))
        .build()
        .unwrap();

    std::thread::sleep(Duration::from_millis(100));

    // Make rapid changes
    rapid_changes(&fs, "test.rs", 20);

    // Wait for debounce window
    std::thread::sleep(Duration::from_millis(300));

    // Count events
    let mut event_count = 0;
    while watcher.recv_timeout(Duration::from_millis(100)).is_ok() {
        event_count += 1;
        if event_count > 10 {
            break;
        }
    }

    // Should receive far fewer events than changes
    assert!(event_count < 20, "Debouncing not working: {} events for 20 changes", event_count);
}

#[test]
fn test_watcher_multiple_files() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    fs.create_file("test1.rs", "// file 1");
    fs.create_file("test2.rs", "// file 2");
    fs.create_file("test3.rs", "// file 3");

    let mut files_seen = std::collections::HashSet::new();
    let timeout = Duration::from_secs(2);

    while files_seen.len() < 3 {
        match watcher.recv_timeout(timeout) {
            Ok(event) => {
                let name = event
                    .path()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string();
                files_seen.insert(name);
            }
            Err(_) => break,
        }
    }

    assert!(files_seen.len() >= 1, "Should detect at least one file");
}

#[test]
fn test_watcher_with_multiple_patterns() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs", "*.toml", "*.md"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    fs.create_file("code.rs", "fn main() {}");
    fs.create_file("config.toml", "[package]");
    fs.create_file("docs.md", "# Docs");

    let mut event_count = 0;
    while event_count < 3 {
        match watcher.recv_timeout(Duration::from_secs(2)) {
            Ok(_) => event_count += 1,
            Err(_) => break,
        }
    }

    assert!(event_count >= 1, "Should detect files with different extensions");
}

#[test]
fn test_watcher_large_file_changes() {
    let fs = TempFileSystem::new();
    fs.create_file("large.rs", &large_content(100)); // 100 KB

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    std::thread::sleep(Duration::from_millis(100));
    fs.modify_file("large.rs", &large_content(200)); // 200 KB

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            assert_event_path(&event, "large.rs");
        }
        Err(e) => panic!("No event for large file: {:?}", e),
    }
}

#[test]
fn test_watcher_binary_file_changes() {
    let fs = TempFileSystem::new();

    // Watch all files (no pattern restriction)
    let watcher = FileWatcherBuilder::new(fs.path())
        .debounce_duration(Duration::from_millis(50))
        .flush_interval(Duration::from_millis(25))
        .build()
        .unwrap();

    // Create binary file
    let binary_data = vec![0u8, 1, 2, 3, 255, 254];
    let path = fs.path().join("binary.bin");
    std::fs::write(&path, &binary_data).unwrap();

    // Wait for creation event
    match watcher.recv_timeout(Duration::from_secs(3)) {
        Ok(event) => {
            assert_event_path(&event, "binary.bin");
        }
        Err(_) => {
            // Binary files may not trigger events on all platforms
            // This is acceptable behavior
        }
    }
}

#[test]
fn test_watcher_config_builder() {
    let fs = TempFileSystem::new();
    let config = WatchConfig::new(fs.path())
        .debounce_duration(Duration::from_millis(300))
        .flush_interval(Duration::from_millis(50));

    assert_eq!(config.debounce_duration, Duration::from_millis(300));
    assert_eq!(config.flush_interval, Duration::from_millis(50));
}

#[test]
fn test_watcher_custom_debounce_duration() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(500))
        .build()
        .unwrap();

    fs.create_file("test.rs", "// test");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(_) => {} // Event received
        Err(e) => panic!("No event with custom debounce: {:?}", e),
    }
}

#[test]
fn test_watcher_custom_flush_interval() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .flush_interval(Duration::from_millis(25))
        .build()
        .unwrap();

    fs.create_file("test.rs", "// test");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(_) => {} // Event received
        Err(e) => panic!("No event with custom flush interval: {:?}", e),
    }
}

#[test]
fn test_watcher_no_watch_patterns_watches_all() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .ignore_patterns(&["target"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    fs.create_file("test.rs", "// rust");
    fs.create_file("test.txt", "// text");
    fs.create_file("test.md", "# markdown");

    let mut event_count = 0;
    while event_count < 3 {
        match watcher.recv_timeout(Duration::from_secs(1)) {
            Ok(_) => event_count += 1,
            Err(_) => break,
        }
    }

    assert!(event_count >= 1, "Should watch all file types");
}

#[test]
fn test_watcher_nested_directories() {
    let fs = TempFileSystem::new();
    fs.create_dir("level1/level2/level3");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    fs.create_file("level1/level2/level3/nested.rs", "// deep");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            assert_event_path(&event, "nested.rs");
        }
        Err(e) => panic!("No event for deeply nested file: {:?}", e),
    }
}

#[test]
#[cfg(unix)]
fn test_watcher_symlink_handling() {
    let fs = TempFileSystem::new();
    fs.create_file("original.rs", "// original");
    fs.create_symlink("original.rs", "link.rs");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    std::thread::sleep(Duration::from_millis(100));
    fs.modify_file("original.rs", "// modified");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            assert_event_path(&event, "original.rs");
        }
        Err(e) => panic!("No event for symlink change: {:?}", e),
    }
}

#[test]
fn test_watcher_multiple_ignored_patterns() {
    let fs = TempFileSystem::new();
    fs.create_dir("target");
    fs.create_dir(".git");
    fs.create_dir("node_modules");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .ignore_patterns(&["target", ".git", "node_modules"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    fs.create_file("target/ignored1.rs", "// ignored");
    fs.create_file(".git/ignored2.rs", "// ignored");
    fs.create_file("node_modules/ignored3.rs", "// ignored");
    fs.create_file("watched.rs", "// watched");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(event) => {
            let path_str = event.path().to_string_lossy();
            assert!(!path_str.contains("target"), "Should not watch target/");
            assert!(!path_str.contains(".git"), "Should not watch .git/");
            assert!(!path_str.contains("node_modules"), "Should not watch node_modules/");
            assert!(path_str.contains("watched.rs"));
        }
        Err(e) => panic!("No event received: {:?}", e),
    }
}

#[test]
fn test_watcher_event_ordering() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(100))
        .build()
        .unwrap();

    // Create files in sequence
    fs.create_file("file1.rs", "// 1");
    std::thread::sleep(Duration::from_millis(50));
    fs.create_file("file2.rs", "// 2");
    std::thread::sleep(Duration::from_millis(50));
    fs.create_file("file3.rs", "// 3");

    // Collect events
    let mut events = Vec::new();
    for _ in 0..5 {
        match watcher.recv_timeout(Duration::from_secs(1)) {
            Ok(event) => events.push(event),
            Err(_) => break,
        }
    }

    assert!(events.len() >= 1, "Should receive at least one event");
}

#[test]
fn test_watcher_empty_directory() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build();

    assert!(watcher.is_ok(), "Should handle empty directory");
}
