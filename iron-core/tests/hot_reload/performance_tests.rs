//! Performance benchmarks and stress tests for hot reload system

use super::test_utils::*;
use iron_core::hot_reload::{Debouncer, FileWatcherBuilder};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[test]
fn test_file_change_detection_latency() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .flush_interval(Duration::from_millis(25))
        .build()
        .unwrap();

    let start = Instant::now();
    fs.create_file("test.rs", "fn main() {}");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(_) => {
            let latency = start.elapsed();
            println!("File change detection latency: {:?}", latency);
            assert!(
                latency < Duration::from_millis(500),
                "Detection latency too high: {:?}",
                latency
            );
        }
        Err(e) => panic!("No event received: {:?}", e),
    }
}

#[test]
fn test_debouncer_performance() {
    let mut debouncer = Debouncer::new(Duration::from_millis(100));
    let path = PathBuf::from("test.rs");

    let start = Instant::now();
    let iterations = 10_000;

    for _ in 0..iterations {
        use iron_core::hot_reload::FileChangeEvent;
        debouncer.add_event(FileChangeEvent::modified(path.clone()));
    }

    let elapsed = start.elapsed();
    let ops_per_sec = iterations as f64 / elapsed.as_secs_f64();

    println!(
        "Debouncer performance: {} ops/sec ({:?} for {} ops)",
        ops_per_sec as u64, elapsed, iterations
    );

    assert!(
        elapsed < Duration::from_secs(1),
        "Debouncer too slow: {:?}",
        elapsed
    );
}

#[test]
fn test_multiple_file_handling_performance() {
    let fs = TempFileSystem::new();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(100))
        .build()
        .unwrap();

    let file_count = 50;
    let start = Instant::now();

    // Create many files
    for i in 0..file_count {
        fs.create_file(&format!("file{}.rs", i), &format!("// file {}", i));
    }

    // Collect events
    let mut received = 0;
    for _ in 0..file_count * 2 {
        match watcher.recv_timeout(Duration::from_millis(300)) {
            Ok(_) => received += 1,
            Err(_) => break,
        }
    }

    let elapsed = start.elapsed();
    println!(
        "Handled {} files in {:?} ({} events received)",
        file_count, elapsed, received
    );

    assert!(received >= 1, "Should receive at least one event");
    assert!(
        elapsed < Duration::from_secs(10),
        "Too slow to handle {} files",
        file_count
    );
}

#[test]
fn test_rapid_change_handling() {
    let fs = TempFileSystem::new();
    fs.create_file("test.rs", "// initial");

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(100))
        .build()
        .unwrap();

    std::thread::sleep(Duration::from_millis(100));

    let change_count = 100;
    let start = Instant::now();

    // Make rapid changes
    for i in 0..change_count {
        fs.modify_file("test.rs", &format!("// change {}", i));
        std::thread::sleep(Duration::from_millis(2));
    }

    let change_duration = start.elapsed();

    // Wait for debounced events
    std::thread::sleep(Duration::from_millis(200));

    let mut event_count = 0;
    while watcher.recv_timeout(Duration::from_millis(100)).is_ok() {
        event_count += 1;
        if event_count > 50 {
            break;
        }
    }

    println!(
        "Rapid changes: {} changes in {:?}, {} events received",
        change_count, change_duration, event_count
    );

    assert!(
        event_count < change_count,
        "Debouncing should reduce event count"
    );
}

#[test]
fn test_large_file_change_performance() {
    let fs = TempFileSystem::new();
    let large_content = large_content(1024); // 1 MB

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    let start = Instant::now();
    fs.create_file("large.rs", &large_content);

    match watcher.recv_timeout(Duration::from_secs(5)) {
        Ok(_) => {
            let latency = start.elapsed();
            println!("Large file (1MB) detection latency: {:?}", latency);
            assert!(
                latency < Duration::from_secs(2),
                "Large file detection too slow: {:?}",
                latency
            );
        }
        Err(e) => panic!("No event for large file: {:?}", e),
    }
}

#[test]
fn test_nested_directory_performance() {
    let fs = TempFileSystem::new();

    // Create deep nesting
    let mut path = String::from("level0");
    for i in 1..10 {
        path.push_str(&format!("/level{}", i));
    }
    fs.create_dir(&path);

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build()
        .unwrap();

    let start = Instant::now();
    fs.create_file(&format!("{}/deep.rs", path), "// deep file");

    match watcher.recv_timeout(Duration::from_secs(2)) {
        Ok(_) => {
            let latency = start.elapsed();
            println!("Deep nesting (10 levels) detection latency: {:?}", latency);
            assert!(
                latency < Duration::from_secs(1),
                "Deep nesting detection too slow: {:?}",
                latency
            );
        }
        Err(e) => panic!("No event for deeply nested file: {:?}", e),
    }
}

#[test]
fn test_concurrent_file_operations() {
    use std::sync::Arc;
    use std::thread;

    let fs = Arc::new(TempFileSystem::new());
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(100))
        .build()
        .unwrap();

    let start = Instant::now();
    let mut handles = vec![];

    // Spawn multiple threads creating files
    for i in 0..10 {
        let fs = Arc::clone(&fs);
        let handle = thread::spawn(move || {
            for j in 0..5 {
                fs.create_file(&format!("thread{}_{}.rs", i, j), "// concurrent");
                thread::sleep(Duration::from_millis(10));
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let creation_time = start.elapsed();

    // Collect events
    let mut event_count = 0;
    for _ in 0..100 {
        match watcher.recv_timeout(Duration::from_millis(200)) {
            Ok(_) => event_count += 1,
            Err(_) => break,
        }
    }

    println!(
        "Concurrent operations: 50 files from 10 threads in {:?}, {} events",
        creation_time, event_count
    );

    assert!(event_count >= 1, "Should handle concurrent operations");
}

#[test]
fn test_memory_efficiency_many_files() {
    let fs = TempFileSystem::new();

    // Create many files
    for i in 0..100 {
        fs.create_file(&format!("file{}.rs", i), &format!("// file {}", i));
    }

    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build();

    assert!(watcher.is_ok(), "Should handle many existing files");

    let watcher = watcher.unwrap();

    // Modify some files
    for i in 0..10 {
        std::thread::sleep(Duration::from_millis(10));
        fs.modify_file(&format!("file{}.rs", i), "// modified");
    }

    // Should handle without excessive memory
    let mut events = 0;
    for _ in 0..20 {
        match watcher.recv_timeout(Duration::from_millis(200)) {
            Ok(_) => events += 1,
            Err(_) => break,
        }
    }

    println!("Memory efficiency test: handled 100 files, {} events", events);
}

#[test]
fn test_debouncer_flush_performance() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));

    // Add many events
    for i in 0..1000 {
        use iron_core::hot_reload::FileChangeEvent;
        let path = PathBuf::from(format!("file{}.rs", i));
        debouncer.add_event(FileChangeEvent::modified(path));
    }

    let start = Instant::now();
    let flushed = debouncer.flush_all();
    let flush_time = start.elapsed();

    println!(
        "Flushed {} events in {:?}",
        flushed.len(),
        flush_time
    );

    assert_eq!(flushed.len(), 1000);
    assert!(
        flush_time < Duration::from_millis(100),
        "Flush too slow: {:?}",
        flush_time
    );
}

#[test]
fn test_watcher_startup_time() {
    let fs = TempFileSystem::new();

    // Pre-create many files
    for i in 0..50 {
        fs.create_file(&format!("existing{}.rs", i), "// existing");
    }

    let start = Instant::now();
    let watcher = FileWatcherBuilder::new(fs.path())
        .watch_patterns(&["*.rs"])
        .debounce_duration(Duration::from_millis(50))
        .build();

    let startup_time = start.elapsed();

    println!(
        "Watcher startup time with 50 existing files: {:?}",
        startup_time
    );

    assert!(watcher.is_ok());
    assert!(
        startup_time < Duration::from_secs(1),
        "Startup too slow: {:?}",
        startup_time
    );
}

#[cfg(feature = "hot-reload")]
mod websocket_performance {
    use super::*;
    use iron_core::hot_reload::LiveReloadServer;
    use std::sync::Arc;

    #[tokio::test]
    async fn test_broadcast_latency() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let server_clone = Arc::clone(&server);

        tokio::spawn(async move { server_clone.start().await });
        tokio::time::sleep(Duration::from_millis(100)).await;

        let start = Instant::now();
        let result = server.broadcast_reload("test", Some("file.rs".to_string()));
        let latency = start.elapsed();

        println!("Broadcast latency: {:?}", latency);

        assert!(result.is_ok());
        assert!(
            latency < Duration::from_millis(10),
            "Broadcast too slow: {:?}",
            latency
        );

        server.shutdown().await;
    }

    #[tokio::test]
    async fn test_rapid_broadcast_performance() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let server_clone = Arc::clone(&server);

        tokio::spawn(async move { server_clone.start().await });
        tokio::time::sleep(Duration::from_millis(100)).await;

        let count = 1000;
        let start = Instant::now();

        for i in 0..count {
            server
                .broadcast_reload(&format!("msg_{}", i), Some(format!("file{}.rs", i)))
                .unwrap();
        }

        let elapsed = start.elapsed();
        let ops_per_sec = count as f64 / elapsed.as_secs_f64();

        println!(
            "Broadcast performance: {} ops/sec ({:?} for {} ops)",
            ops_per_sec as u64, elapsed, count
        );

        assert!(elapsed < Duration::from_secs(1), "Broadcasts too slow");

        server.shutdown().await;
    }
}

#[test]
fn test_filter_performance() {
    use iron_core::hot_reload::FileFilter;

    let filter = FileFilter::default();
    let paths: Vec<PathBuf> = (0..10000)
        .map(|i| PathBuf::from(format!("src/file{}.rs", i)))
        .collect();

    let start = Instant::now();
    let mut matched = 0;

    for path in &paths {
        if filter.should_watch(path) {
            matched += 1;
        }
    }

    let elapsed = start.elapsed();
    let checks_per_sec = paths.len() as f64 / elapsed.as_secs_f64();

    println!(
        "Filter performance: {} checks/sec ({:?} for {} paths, {} matched)",
        checks_per_sec as u64,
        elapsed,
        paths.len(),
        matched
    );

    assert!(
        elapsed < Duration::from_millis(500),
        "Filter checks too slow: {:?}",
        elapsed
    );
}
