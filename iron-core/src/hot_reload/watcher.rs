//! File system watcher implementation

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use notify::{
    Config, Error as NotifyError, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
};

use super::debouncer::Debouncer;
use super::events::FileChangeEvent;
use super::filter::FileFilter;

/// Errors that can occur during file watching
#[derive(Debug, thiserror::Error)]
pub enum WatchError {
    #[error("Failed to initialize watcher: {0}")]
    InitError(String),

    #[error("Failed to watch path {path}: {source}")]
    WatchPath {
        path: PathBuf,
        source: NotifyError,
    },

    #[error("Invalid watch path: {0}")]
    InvalidPath(String),

    #[error("Watcher stopped")]
    Stopped,

    #[error("Permission denied: {0}")]
    PermissionDenied(String),
}

/// File watcher configuration
#[derive(Debug, Clone)]
pub struct WatchConfig {
    /// Root path to watch
    pub watch_path: PathBuf,
    /// File filter
    pub filter: FileFilter,
    /// Debounce duration
    pub debounce_duration: Duration,
    /// Flush interval for debouncer
    pub flush_interval: Duration,
}

impl WatchConfig {
    /// Create a new watch configuration
    pub fn new<P: AsRef<Path>>(watch_path: P) -> Self {
        Self {
            watch_path: watch_path.as_ref().to_path_buf(),
            filter: FileFilter::default(),
            debounce_duration: Duration::from_millis(200),
            flush_interval: Duration::from_millis(100),
        }
    }

    /// Set the file filter
    pub fn filter(mut self, filter: FileFilter) -> Self {
        self.filter = filter;
        self
    }

    /// Set the debounce duration
    pub fn debounce_duration(mut self, duration: Duration) -> Self {
        self.debounce_duration = duration;
        self
    }

    /// Set the flush interval
    pub fn flush_interval(mut self, interval: Duration) -> Self {
        self.flush_interval = interval;
        self
    }
}

/// File system watcher
pub struct FileWatcher {
    /// Configuration
    config: WatchConfig,
    /// Event receiver
    receiver: Receiver<FileChangeEvent>,
    /// Watcher handle (kept alive)
    _watcher: RecommendedWatcher,
}

impl FileWatcher {
    /// Create a new file watcher
    pub fn new(config: WatchConfig) -> Result<Self, WatchError> {
        // Validate watch path
        if !config.watch_path.exists() {
            return Err(WatchError::InvalidPath(format!(
                "Path does not exist: {}",
                config.watch_path.display()
            )));
        }

        // Create channels
        let (event_tx, event_rx) = channel();
        let (notify_tx, notify_rx) = channel();

        // Create notify watcher
        let watcher = RecommendedWatcher::new(
            move |result: Result<Event, NotifyError>| {
                if let Ok(event) = result {
                    let _ = notify_tx.send(event);
                }
            },
            Config::default(),
        )
        .map_err(|e| WatchError::InitError(e.to_string()))?;

        // Start processing thread
        let filter = config.filter.clone();
        let debounce_duration = config.debounce_duration;
        let flush_interval = config.flush_interval;

        thread::spawn(move || {
            process_events(notify_rx, event_tx, filter, debounce_duration, flush_interval);
        });

        Ok(Self {
            config,
            receiver: event_rx,
            _watcher: watcher,
        })
    }

    /// Start watching the configured path
    pub fn watch(mut self) -> Result<Self, WatchError> {
        self._watcher
            .watch(&self.config.watch_path, RecursiveMode::Recursive)
            .map_err(|e| WatchError::WatchPath {
                path: self.config.watch_path.clone(),
                source: e,
            })?;

        Ok(self)
    }

    /// Get the event receiver
    pub fn receiver(&self) -> &Receiver<FileChangeEvent> {
        &self.receiver
    }

    /// Try to receive an event with timeout
    pub fn recv_timeout(&self, timeout: Duration) -> Result<FileChangeEvent, RecvTimeoutError> {
        self.receiver.recv_timeout(timeout)
    }

    /// Get an iterator over events
    pub fn events(&self) -> impl Iterator<Item = FileChangeEvent> + '_ {
        self.receiver.iter()
    }
}

/// Process notify events and convert to file change events
fn process_events(
    notify_rx: Receiver<Event>,
    event_tx: Sender<FileChangeEvent>,
    filter: FileFilter,
    debounce_duration: Duration,
    flush_interval: Duration,
) {
    let mut debouncer = Debouncer::new(debounce_duration);
    let last_flush = Arc::new(Mutex::new(std::time::Instant::now()));

    loop {
        // Try to receive event with timeout for periodic flushing
        match notify_rx.recv_timeout(flush_interval) {
            Ok(event) => {
                // Convert notify event to file change event
                if let Some(file_event) = convert_notify_event(event, &filter) {
                    // Add to debouncer
                    if let Some(debounced) = debouncer.add_event(file_event) {
                        let _ = event_tx.send(debounced);
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                // Periodic flush
                let mut last = last_flush.lock().unwrap();
                if last.elapsed() >= flush_interval {
                    for expired in debouncer.flush_expired() {
                        let _ = event_tx.send(expired);
                    }
                    *last = std::time::Instant::now();
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                // Channel closed, flush all and exit
                for event in debouncer.flush_all() {
                    let _ = event_tx.send(event);
                }
                break;
            }
        }
    }
}

/// Convert notify event to file change event
fn convert_notify_event(event: Event, filter: &FileFilter) -> Option<FileChangeEvent> {
    match event.kind {
        EventKind::Create(_) => {
            for path in event.paths {
                if filter.should_watch(&path) {
                    return Some(FileChangeEvent::created(path));
                }
            }
            None
        }
        EventKind::Modify(_) => {
            for path in event.paths {
                if filter.should_watch(&path) {
                    return Some(FileChangeEvent::modified(path));
                }
            }
            None
        }
        EventKind::Remove(_) => {
            for path in event.paths {
                if filter.should_watch(&path) {
                    return Some(FileChangeEvent::deleted(path));
                }
            }
            None
        }
        EventKind::Access(_) => None, // Ignore access events
        EventKind::Any | EventKind::Other => None, // Ignore other events
    }
}

/// Builder for file watcher
pub struct FileWatcherBuilder {
    watch_path: PathBuf,
    filter: FileFilter,
    debounce_duration: Duration,
    flush_interval: Duration,
}

impl FileWatcherBuilder {
    /// Create a new builder
    pub fn new<P: AsRef<Path>>(watch_path: P) -> Self {
        Self {
            watch_path: watch_path.as_ref().to_path_buf(),
            filter: FileFilter::default(),
            debounce_duration: Duration::from_millis(200),
            flush_interval: Duration::from_millis(100),
        }
    }

    /// Set watch patterns
    pub fn watch_patterns(mut self, patterns: &[&str]) -> Self {
        self.filter = self.filter.watch_patterns(patterns);
        self
    }

    /// Set ignore patterns
    pub fn ignore_patterns(mut self, patterns: &[&str]) -> Self {
        self.filter = self.filter.ignore_patterns(patterns);
        self
    }

    /// Set debounce duration
    pub fn debounce_duration(mut self, duration: Duration) -> Self {
        self.debounce_duration = duration;
        self
    }

    /// Set flush interval
    pub fn flush_interval(mut self, interval: Duration) -> Self {
        self.flush_interval = interval;
        self
    }

    /// Build and start the watcher
    pub fn build(self) -> Result<FileWatcher, WatchError> {
        let config = WatchConfig {
            watch_path: self.watch_path,
            filter: self.filter,
            debounce_duration: self.debounce_duration,
            flush_interval: self.flush_interval,
        };

        FileWatcher::new(config)?.watch()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_watch_config() {
        let config = WatchConfig::new("./src")
            .debounce_duration(Duration::from_millis(300))
            .flush_interval(Duration::from_millis(50));

        assert_eq!(config.watch_path, PathBuf::from("./src"));
        assert_eq!(config.debounce_duration, Duration::from_millis(300));
        assert_eq!(config.flush_interval, Duration::from_millis(50));
    }

    #[test]
    fn test_builder() {
        let builder = FileWatcherBuilder::new("./src")
            .watch_patterns(&["*.rs"])
            .ignore_patterns(&["target"])
            .debounce_duration(Duration::from_millis(300));

        // Can't test build without a real directory
        assert_eq!(builder.watch_path, PathBuf::from("./src"));
    }

    #[test]
    fn test_invalid_path() {
        let config = WatchConfig::new("/nonexistent/path");
        let result = FileWatcher::new(config);

        assert!(result.is_err());
        if let Err(WatchError::InvalidPath(_)) = result {
            // Expected
        } else {
            panic!("Expected InvalidPath error");
        }
    }
}
