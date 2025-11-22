//! Debouncing logic for file change events

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::events::FileChangeEvent;

/// Debouncer for file change events
///
/// Collects rapid file changes and emits consolidated events
/// after a quiet period to avoid processing duplicate events.
#[derive(Debug)]
pub struct Debouncer {
    /// Pending events by file path
    pending: HashMap<PathBuf, (FileChangeEvent, Instant)>,
    /// Debounce window duration
    debounce_duration: Duration,
}

impl Default for Debouncer {
    fn default() -> Self {
        Self::new(Duration::from_millis(200))
    }
}

impl Debouncer {
    /// Create a new debouncer with specified duration
    pub fn new(debounce_duration: Duration) -> Self {
        Self {
            pending: HashMap::new(),
            debounce_duration,
        }
    }

    /// Add an event to the debouncer
    ///
    /// Returns None if event should be debounced,
    /// Some(event) if a previous event should be emitted
    pub fn add_event(&mut self, event: FileChangeEvent) -> Option<FileChangeEvent> {
        let now = Instant::now();
        let path = event.path().clone();

        // Check if we have a pending event for this path
        if let Some((pending_event, last_time)) = self.pending.get(&path) {
            // If debounce window has passed, emit the pending event
            if now.duration_since(*last_time) >= self.debounce_duration {
                let old_event = pending_event.clone();
                self.pending.insert(path, (event, now));
                return Some(old_event);
            }
            // Otherwise, update the pending event
            self.pending.insert(path, (event, now));
            None
        } else {
            // No pending event, add to pending
            self.pending.insert(path, (event, now));
            None
        }
    }

    /// Flush expired events
    ///
    /// Returns all events that have exceeded the debounce window
    pub fn flush_expired(&mut self) -> Vec<FileChangeEvent> {
        let now = Instant::now();
        let mut expired = Vec::new();

        // Collect expired event paths
        let expired_paths: Vec<PathBuf> = self
            .pending
            .iter()
            .filter(|(_, (_, last_time))| now.duration_since(*last_time) >= self.debounce_duration)
            .map(|(path, _)| path.clone())
            .collect();

        // Remove and collect expired events
        for path in expired_paths {
            if let Some((event, _)) = self.pending.remove(&path) {
                expired.push(event);
            }
        }

        expired
    }

    /// Get the number of pending events
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// Clear all pending events
    pub fn clear(&mut self) {
        self.pending.clear();
    }

    /// Flush all pending events regardless of time
    pub fn flush_all(&mut self) -> Vec<FileChangeEvent> {
        let events: Vec<_> = self.pending.values().map(|(e, _)| e.clone()).collect();
        self.pending.clear();
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_debounce_basic() {
        let mut debouncer = Debouncer::new(Duration::from_millis(50));
        let path = PathBuf::from("test.rs");

        // First event should be pending
        let result = debouncer.add_event(FileChangeEvent::modified(path.clone()));
        assert!(result.is_none());
        assert_eq!(debouncer.pending_count(), 1);
    }

    #[test]
    fn test_debounce_rapid_events() {
        let mut debouncer = Debouncer::new(Duration::from_millis(50));
        let path = PathBuf::from("test.rs");

        // Add multiple rapid events
        debouncer.add_event(FileChangeEvent::modified(path.clone()));
        debouncer.add_event(FileChangeEvent::modified(path.clone()));
        debouncer.add_event(FileChangeEvent::modified(path.clone()));

        // Should only have one pending event
        assert_eq!(debouncer.pending_count(), 1);
    }

    #[test]
    fn test_debounce_window_expiry() {
        let mut debouncer = Debouncer::new(Duration::from_millis(50));
        let path = PathBuf::from("test.rs");

        // Add event
        debouncer.add_event(FileChangeEvent::modified(path.clone()));

        // Wait for debounce window
        thread::sleep(Duration::from_millis(60));

        // Add another event - should emit the first one
        let result = debouncer.add_event(FileChangeEvent::modified(path.clone()));
        assert!(result.is_some());
    }

    #[test]
    fn test_flush_expired() {
        let mut debouncer = Debouncer::new(Duration::from_millis(50));

        // Add events
        debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test1.rs")));
        debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test2.rs")));

        // Wait for expiry
        thread::sleep(Duration::from_millis(60));

        // Flush should return both events
        let expired = debouncer.flush_expired();
        assert_eq!(expired.len(), 2);
        assert_eq!(debouncer.pending_count(), 0);
    }

    #[test]
    fn test_multiple_files() {
        let mut debouncer = Debouncer::default();

        // Add events for different files
        debouncer.add_event(FileChangeEvent::modified(PathBuf::from("file1.rs")));
        debouncer.add_event(FileChangeEvent::modified(PathBuf::from("file2.rs")));
        debouncer.add_event(FileChangeEvent::modified(PathBuf::from("file3.rs")));

        assert_eq!(debouncer.pending_count(), 3);
    }

    #[test]
    fn test_flush_all() {
        let mut debouncer = Debouncer::default();

        // Add events
        debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test1.rs")));
        debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test2.rs")));

        // Flush all immediately
        let all = debouncer.flush_all();
        assert_eq!(all.len(), 2);
        assert_eq!(debouncer.pending_count(), 0);
    }

    #[test]
    fn test_clear() {
        let mut debouncer = Debouncer::default();

        debouncer.add_event(FileChangeEvent::modified(PathBuf::from("test.rs")));
        assert_eq!(debouncer.pending_count(), 1);

        debouncer.clear();
        assert_eq!(debouncer.pending_count(), 0);
    }
}
