//! File change event types and utilities

use std::path::PathBuf;
use std::time::SystemTime;

/// Type of file system change detected
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeType {
    /// File was modified
    Modified,
    /// File was created
    Created,
    /// File was deleted
    Deleted,
    /// File was renamed/moved
    Renamed { from: PathBuf, to: PathBuf },
}

/// File change event with metadata
#[derive(Debug, Clone)]
pub struct FileChangeEvent {
    /// Type of change
    pub change_type: ChangeType,
    /// Path to the changed file
    pub path: PathBuf,
    /// Timestamp when event was detected
    pub timestamp: SystemTime,
}

impl FileChangeEvent {
    /// Create a new file change event
    pub fn new(change_type: ChangeType, path: PathBuf) -> Self {
        Self {
            change_type,
            path,
            timestamp: SystemTime::now(),
        }
    }

    /// Create a modified event
    pub fn modified(path: PathBuf) -> Self {
        Self::new(ChangeType::Modified, path)
    }

    /// Create a created event
    pub fn created(path: PathBuf) -> Self {
        Self::new(ChangeType::Created, path)
    }

    /// Create a deleted event
    pub fn deleted(path: PathBuf) -> Self {
        Self::new(ChangeType::Deleted, path)
    }

    /// Create a renamed event
    pub fn renamed(from: PathBuf, to: PathBuf) -> Self {
        Self {
            change_type: ChangeType::Renamed {
                from: from.clone(),
                to: to.clone(),
            },
            path: to,
            timestamp: SystemTime::now(),
        }
    }

    /// Get the file path
    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    /// Get the change type
    pub fn change_type(&self) -> &ChangeType {
        &self.change_type
    }

    /// Get the timestamp
    pub fn timestamp(&self) -> SystemTime {
        self.timestamp
    }

    /// Check if event is a modification
    pub fn is_modified(&self) -> bool {
        matches!(self.change_type, ChangeType::Modified)
    }

    /// Check if event is a creation
    pub fn is_created(&self) -> bool {
        matches!(self.change_type, ChangeType::Created)
    }

    /// Check if event is a deletion
    pub fn is_deleted(&self) -> bool {
        matches!(self.change_type, ChangeType::Deleted)
    }

    /// Check if event is a rename
    pub fn is_renamed(&self) -> bool {
        matches!(self.change_type, ChangeType::Renamed { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_creation() {
        let path = PathBuf::from("test.rs");
        let event = FileChangeEvent::modified(path.clone());

        assert_eq!(event.path(), &path);
        assert!(event.is_modified());
        assert!(!event.is_created());
        assert!(!event.is_deleted());
        assert!(!event.is_renamed());
    }

    #[test]
    fn test_event_types() {
        let path = PathBuf::from("test.rs");

        let modified = FileChangeEvent::modified(path.clone());
        assert!(modified.is_modified());

        let created = FileChangeEvent::created(path.clone());
        assert!(created.is_created());

        let deleted = FileChangeEvent::deleted(path.clone());
        assert!(deleted.is_deleted());

        let renamed = FileChangeEvent::renamed(path.clone(), PathBuf::from("new.rs"));
        assert!(renamed.is_renamed());
    }

    #[test]
    fn test_renamed_event() {
        let from = PathBuf::from("old.rs");
        let to = PathBuf::from("new.rs");
        let event = FileChangeEvent::renamed(from.clone(), to.clone());

        if let ChangeType::Renamed {
            from: from_path,
            to: to_path,
        } = event.change_type()
        {
            assert_eq!(from_path, &from);
            assert_eq!(to_path, &to);
        } else {
            panic!("Expected Renamed event");
        }
    }

    #[test]
    fn test_timestamp() {
        let event = FileChangeEvent::modified(PathBuf::from("test.rs"));
        let now = SystemTime::now();

        // Timestamp should be very recent (within 1 second)
        let duration = now.duration_since(event.timestamp()).unwrap();
        assert!(duration.as_secs() < 1);
    }
}
