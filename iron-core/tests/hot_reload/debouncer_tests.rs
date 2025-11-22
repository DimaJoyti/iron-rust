//! Debouncer comprehensive tests

use iron_core::hot_reload::{Debouncer, FileChangeEvent};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

#[test]
fn test_debouncer_creation() {
    let debouncer = Debouncer::new(Duration::from_millis(100));
    assert_eq!(debouncer.pending_count(), 0);
}

#[test]
fn test_debouncer_default() {
    let debouncer = Debouncer::default();
    assert_eq!(debouncer.pending_count(), 0);
}

#[test]
fn test_debouncer_single_event() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));
    let path = PathBuf::from("test.rs");

    let result = debouncer.add_event(FileChangeEvent::modified(path.clone()));
    assert!(result.is_none(), "First event should be pending");
    assert_eq!(debouncer.pending_count(), 1);
}

#[test]
fn test_debouncer_rapid_events_same_file() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));
    let path = PathBuf::from("test.rs");

    // Add multiple rapid events for same file
    for _ in 0..10 {
        debouncer.add_event(FileChangeEvent::modified(path.clone()));
    }

    // Should only have one pending event
    assert_eq!(debouncer.pending_count(), 1);
}

#[test]
fn test_debouncer_multiple_files() {
    let mut debouncer = Debouncer::new(Duration::from_millis(100));

    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("file1.rs")));
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("file2.rs")));
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("file3.rs")));

    assert_eq!(debouncer.pending_count(), 3);
}

#[test]
fn test_debouncer_window_expiry() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));
    let path = PathBuf::from("test.rs");

    debouncer.add_event(FileChangeEvent::modified(path.clone()));
    assert_eq!(debouncer.pending_count(), 1);

    // Wait for debounce window to expire
    thread::sleep(Duration::from_millis(60));

    // Add another event - should emit the first one
    let result = debouncer.add_event(FileChangeEvent::modified(path.clone()));
    assert!(result.is_some(), "Should emit previous event after window expires");
    assert_eq!(debouncer.pending_count(), 1);
}

#[test]
fn test_debouncer_flush_expired() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));

    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test1.rs")));
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test2.rs")));

    // Wait for expiry
    thread::sleep(Duration::from_millis(60));

    let expired = debouncer.flush_expired();
    assert_eq!(expired.len(), 2, "Should flush both expired events");
    assert_eq!(debouncer.pending_count(), 0);
}

#[test]
fn test_debouncer_flush_all() {
    let mut debouncer = Debouncer::new(Duration::from_millis(1000));

    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test1.rs")));
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test2.rs")));
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test3.rs")));

    // Flush immediately without waiting
    let all = debouncer.flush_all();
    assert_eq!(all.len(), 3, "Should flush all events");
    assert_eq!(debouncer.pending_count(), 0);
}

#[test]
fn test_debouncer_clear() {
    let mut debouncer = Debouncer::new(Duration::from_millis(100));

    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test1.rs")));
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test2.rs")));

    assert_eq!(debouncer.pending_count(), 2);

    debouncer.clear();
    assert_eq!(debouncer.pending_count(), 0);
}

#[test]
fn test_debouncer_partial_expiry() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));

    // Add first event
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test1.rs")));

    // Wait for first to expire
    thread::sleep(Duration::from_millis(60));

    // Add second event (should not expire yet)
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test2.rs")));

    // Flush expired
    let expired = debouncer.flush_expired();
    assert_eq!(expired.len(), 1, "Should only flush first event");
    assert_eq!(debouncer.pending_count(), 1, "Second event should remain");
}

#[test]
fn test_debouncer_zero_duration() {
    let mut debouncer = Debouncer::new(Duration::from_millis(0));
    let path = PathBuf::from("test.rs");

    debouncer.add_event(FileChangeEvent::modified(path.clone()));

    // Even with zero duration, event should be pending until explicitly flushed
    assert_eq!(debouncer.pending_count(), 1);

    let flushed = debouncer.flush_all();
    assert_eq!(flushed.len(), 1);
}

#[test]
fn test_debouncer_long_duration() {
    let mut debouncer = Debouncer::new(Duration::from_secs(10));
    let path = PathBuf::from("test.rs");

    debouncer.add_event(FileChangeEvent::modified(path.clone()));
    assert_eq!(debouncer.pending_count(), 1);

    // Should not expire even after 100ms
    thread::sleep(Duration::from_millis(100));
    let expired = debouncer.flush_expired();
    assert_eq!(expired.len(), 0, "Should not expire with long duration");
    assert_eq!(debouncer.pending_count(), 1);
}

#[test]
fn test_debouncer_different_event_types() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));
    let path = PathBuf::from("test.rs");

    // Different event types for same file
    debouncer.add_event(FileChangeEvent::created(path.clone()));
    debouncer.add_event(FileChangeEvent::modified(path.clone()));
    debouncer.add_event(FileChangeEvent::deleted(path.clone()));

    // Should only keep latest event for each file
    assert_eq!(debouncer.pending_count(), 1);
}

#[test]
fn test_debouncer_event_replacement() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));
    let path = PathBuf::from("test.rs");

    debouncer.add_event(FileChangeEvent::created(path.clone()));
    debouncer.add_event(FileChangeEvent::modified(path.clone()));

    // Latest event should replace previous
    assert_eq!(debouncer.pending_count(), 1);

    let flushed = debouncer.flush_all();
    assert_eq!(flushed.len(), 1);
    assert!(flushed[0].is_modified(), "Should have latest event type");
}

#[test]
fn test_debouncer_concurrent_operations() {
    use std::sync::{Arc, Mutex};

    let debouncer = Arc::new(Mutex::new(Debouncer::new(Duration::from_millis(100))));
    let mut handles = vec![];

    // Spawn multiple threads adding events
    for i in 0..10 {
        let debouncer = Arc::clone(&debouncer);
        let handle = thread::spawn(move || {
            let path = PathBuf::from(format!("file{}.rs", i));
            debouncer
                .lock()
                .unwrap()
                .add_event(FileChangeEvent::modified(path));
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let count = debouncer.lock().unwrap().pending_count();
    assert_eq!(count, 10, "Should have all events from concurrent threads");
}

#[test]
fn test_debouncer_high_frequency_updates() {
    let mut debouncer = Debouncer::new(Duration::from_millis(100));
    let path = PathBuf::from("test.rs");

    // Simulate very high frequency updates
    for _ in 0..1000 {
        debouncer.add_event(FileChangeEvent::modified(path.clone()));
    }

    // Should still only have one pending event
    assert_eq!(debouncer.pending_count(), 1);
}

#[test]
fn test_debouncer_mixed_operations() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));

    // Add events
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("file1.rs")));
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("file2.rs")));

    // Wait for some to expire
    thread::sleep(Duration::from_millis(30));

    // Add more events
    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("file3.rs")));

    // Wait for first batch to expire
    thread::sleep(Duration::from_millis(30));

    let expired = debouncer.flush_expired();
    assert!(expired.len() >= 1, "Should have at least some expired events");
}

#[test]
fn test_debouncer_empty_flush() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));

    // Flush with no events
    let expired = debouncer.flush_expired();
    assert_eq!(expired.len(), 0);

    let all = debouncer.flush_all();
    assert_eq!(all.len(), 0);
}

#[test]
fn test_debouncer_multiple_flush_calls() {
    let mut debouncer = Debouncer::new(Duration::from_millis(50));

    debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test.rs")));

    // First flush
    let first = debouncer.flush_all();
    assert_eq!(first.len(), 1);

    // Second flush should be empty
    let second = debouncer.flush_all();
    assert_eq!(second.len(), 0);
}
