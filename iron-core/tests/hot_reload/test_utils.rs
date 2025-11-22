//! Test utilities and mocks for hot reload testing

use iron_core::hot_reload::{FileChangeEvent, FileFilter};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

#[cfg(feature = "hot-reload")]
use iron_core::hot_reload::ReloadMessage;
#[cfg(feature = "hot-reload")]
use futures_util::{SinkExt, StreamExt};
#[cfg(feature = "hot-reload")]
use tokio::net::TcpStream;
#[cfg(feature = "hot-reload")]
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

/// Temporary file system for testing
pub struct TempFileSystem {
    dir: TempDir,
}

impl TempFileSystem {
    /// Create a new temporary file system
    pub fn new() -> Self {
        Self {
            dir: TempDir::new().expect("Failed to create temp dir"),
        }
    }

    /// Get the root path
    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Create a file with content
    pub fn create_file<P: AsRef<Path>>(&self, path: P, content: &str) -> PathBuf {
        let full_path = self.dir.path().join(path);

        // Create parent directories if needed
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).expect("Failed to create parent directories");
        }

        fs::write(&full_path, content).expect("Failed to write file");
        full_path
    }

    /// Create a directory
    pub fn create_dir<P: AsRef<Path>>(&self, path: P) -> PathBuf {
        let full_path = self.dir.path().join(path);
        fs::create_dir_all(&full_path).expect("Failed to create directory");
        full_path
    }

    /// Modify a file
    pub fn modify_file<P: AsRef<Path>>(&self, path: P, content: &str) {
        let full_path = self.dir.path().join(path);
        fs::write(&full_path, content).expect("Failed to modify file");
    }

    /// Append to a file
    pub fn append_file<P: AsRef<Path>>(&self, path: P, content: &str) {
        let full_path = self.dir.path().join(path);
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&full_path)
            .expect("Failed to open file");
        file.write_all(content.as_bytes())
            .expect("Failed to append to file");
    }

    /// Delete a file
    pub fn delete_file<P: AsRef<Path>>(&self, path: P) {
        let full_path = self.dir.path().join(path);
        fs::remove_file(&full_path).expect("Failed to delete file");
    }

    /// Rename a file
    pub fn rename_file<P1: AsRef<Path>, P2: AsRef<Path>>(&self, from: P1, to: P2) {
        let from_path = self.dir.path().join(from);
        let to_path = self.dir.path().join(to);
        fs::rename(&from_path, &to_path).expect("Failed to rename file");
    }

    /// Check if file exists
    pub fn exists<P: AsRef<Path>>(&self, path: P) -> bool {
        self.dir.path().join(path).exists()
    }

    /// Read file content
    pub fn read_file<P: AsRef<Path>>(&self, path: P) -> String {
        let full_path = self.dir.path().join(path);
        fs::read_to_string(&full_path).expect("Failed to read file")
    }

    /// Create a symlink
    #[cfg(unix)]
    pub fn create_symlink<P1: AsRef<Path>, P2: AsRef<Path>>(&self, src: P1, dst: P2) -> PathBuf {
        let src_path = self.dir.path().join(src);
        let dst_path = self.dir.path().join(dst);
        std::os::unix::fs::symlink(&src_path, &dst_path).expect("Failed to create symlink");
        dst_path
    }
}

impl Default for TempFileSystem {
    fn default() -> Self {
        Self::new()
    }
}

/// Event collector for testing
#[derive(Debug, Clone)]
pub struct EventCollector {
    events: Arc<Mutex<Vec<FileChangeEvent>>>,
}

impl EventCollector {
    /// Create a new event collector
    pub fn new() -> Self {
        Self {
            events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Add an event
    pub fn add(&self, event: FileChangeEvent) {
        self.events.lock().unwrap().push(event);
    }

    /// Get all events
    pub fn events(&self) -> Vec<FileChangeEvent> {
        self.events.lock().unwrap().clone()
    }

    /// Get event count
    pub fn count(&self) -> usize {
        self.events.lock().unwrap().len()
    }

    /// Clear all events
    pub fn clear(&self) {
        self.events.lock().unwrap().clear();
    }

    /// Wait for at least n events with timeout
    pub fn wait_for_events(&self, count: usize, timeout: Duration) -> bool {
        let start = std::time::Instant::now();
        while start.elapsed() < timeout {
            if self.count() >= count {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    /// Find event by path
    pub fn find_by_path(&self, path: &Path) -> Option<FileChangeEvent> {
        self.events()
            .into_iter()
            .find(|e| e.path() == path)
    }
}

impl Default for EventCollector {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock WebSocket client for testing
#[cfg(feature = "hot-reload")]
pub struct MockWebSocketClient {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
    messages: Arc<Mutex<Vec<ReloadMessage>>>,
}

#[cfg(feature = "hot-reload")]
impl MockWebSocketClient {
    /// Connect to a LiveReload server
    pub async fn connect(url: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let (ws, _) = connect_async(url).await?;
        Ok(Self {
            ws,
            messages: Arc::new(Mutex::new(Vec::new())),
        })
    }

    /// Send a message to the server
    pub async fn send(&mut self, msg: ReloadMessage) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string(&msg)?;
        self.ws
            .send(tokio_tungstenite::tungstenite::Message::Text(json))
            .await?;
        Ok(())
    }

    /// Receive a message from the server
    pub async fn recv(&mut self) -> Result<Option<ReloadMessage>, Box<dyn std::error::Error>> {
        match tokio::time::timeout(Duration::from_secs(5), self.ws.next()).await {
            Ok(Some(Ok(tokio_tungstenite::tungstenite::Message::Text(text)))) => {
                let msg: ReloadMessage = serde_json::from_str(&text)?;
                self.messages.lock().unwrap().push(msg.clone());
                Ok(Some(msg))
            }
            Ok(Some(Ok(_))) => Ok(None),
            Ok(Some(Err(e))) => Err(Box::new(e)),
            Ok(None) => Ok(None),
            Err(_) => Ok(None), // Timeout
        }
    }

    /// Get all received messages
    pub fn messages(&self) -> Vec<ReloadMessage> {
        self.messages.lock().unwrap().clone()
    }

    /// Wait for a specific message type
    pub async fn wait_for_reload(&mut self) -> Result<bool, Box<dyn std::error::Error>> {
        for _ in 0..10 {
            if let Some(msg) = self.recv().await? {
                if matches!(msg, ReloadMessage::Reload { .. }) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Close the connection
    pub async fn close(mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.ws.close(None).await?;
        Ok(())
    }
}

/// Helper to wait for a condition with timeout
pub fn wait_for<F>(timeout: Duration, mut condition: F) -> bool
where
    F: FnMut() -> bool,
{
    let start = std::time::Instant::now();
    while start.elapsed() < timeout {
        if condition() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

/// Helper to create a test file filter
pub fn test_filter() -> FileFilter {
    FileFilter::new()
        .watch_patterns(&["*.rs", "*.toml", "*.md"])
        .ignore_patterns(&["target", ".git", "node_modules"])
}

/// Helper to create rapid file changes
pub fn rapid_changes(fs: &TempFileSystem, file: &str, count: usize) {
    for i in 0..count {
        fs.modify_file(file, &format!("// Change {}", i));
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Helper to create large file content
pub fn large_content(size_kb: usize) -> String {
    let line = "// This is a line of code in a large file\n";
    let lines_needed = (size_kb * 1024) / line.len();
    line.repeat(lines_needed)
}

/// Helper to assert event path
pub fn assert_event_path(event: &FileChangeEvent, expected_name: &str) {
    let path_str = event.path().to_string_lossy();
    assert!(
        path_str.contains(expected_name),
        "Event path '{}' does not contain '{}'",
        path_str,
        expected_name
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temp_filesystem_creation() {
        let fs = TempFileSystem::new();
        assert!(fs.path().exists());
    }

    #[test]
    fn test_temp_filesystem_file_operations() {
        let fs = TempFileSystem::new();

        // Create file
        let path = fs.create_file("test.rs", "fn main() {}");
        assert!(path.exists());
        assert_eq!(fs.read_file("test.rs"), "fn main() {}");

        // Modify file
        fs.modify_file("test.rs", "fn main() { println!(\"hi\"); }");
        assert!(fs.read_file("test.rs").contains("println!"));

        // Delete file
        fs.delete_file("test.rs");
        assert!(!fs.exists("test.rs"));
    }

    #[test]
    fn test_temp_filesystem_directories() {
        let fs = TempFileSystem::new();

        let dir = fs.create_dir("src/nested");
        assert!(dir.exists());
        assert!(dir.is_dir());

        fs.create_file("src/nested/file.rs", "content");
        assert!(fs.exists("src/nested/file.rs"));
    }

    #[test]
    fn test_event_collector() {
        let collector = EventCollector::new();
        assert_eq!(collector.count(), 0);

        collector.add(FileChangeEvent::modified(PathBuf::from("test.rs")));
        assert_eq!(collector.count(), 1);

        let events = collector.events();
        assert_eq!(events.len(), 1);
        assert!(events[0].is_modified());

        collector.clear();
        assert_eq!(collector.count(), 0);
    }

    #[test]
    fn test_wait_for() {
        // Should timeout (value never becomes true)
        let result = wait_for(Duration::from_millis(50), || false);
        assert!(!result);

        // Should succeed
        let result = wait_for(Duration::from_millis(50), || true);
        assert!(result);
    }

    #[test]
    fn test_large_content_generator() {
        let content = large_content(1); // 1 KB
        // Content should be at least close to 1 KB
        assert!(content.len() >= 900, "Content too small: {}", content.len());
        assert!(content.len() <= 1200, "Content too large: {}", content.len());
    }
}
