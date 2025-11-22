//! Hot reload module for Iron framework
//!
//! Provides file watching and browser auto-reload capabilities for development.
//! Combines file system watching with LiveReload WebSocket server for seamless
//! development experience.
//!
//! # File Watcher Example
//!
//! ```no_run
//! use iron_core::hot_reload::{FileWatcherBuilder, FileChangeEvent};
//! use std::time::Duration;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let watcher = FileWatcherBuilder::new("./src")
//!     .watch_patterns(&["*.rs", "*.toml"])
//!     .ignore_patterns(&["target", ".git"])
//!     .debounce_duration(Duration::from_millis(200))
//!     .build()?;
//!
//! for event in watcher.events() {
//!     match event {
//!         e if e.is_modified() => println!("Modified: {:?}", e.path()),
//!         e if e.is_created() => println!("Created: {:?}", e.path()),
//!         e if e.is_deleted() => println!("Deleted: {:?}", e.path()),
//!         _ => {}
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # LiveReload Example
//!
//! ```no_run
//! use iron_core::hot_reload::LiveReloadServer;
//! use std::sync::Arc;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let server = Arc::new(LiveReloadServer::default()?);
//! let server_clone = Arc::clone(&server);
//!
//! // Start server in background
//! tokio::spawn(async move {
//!     server_clone.start().await
//! });
//!
//! // Broadcast reload when files change
//! server.broadcast_reload("file_changed", Some("src/app.rs".to_string()))?;
//! # Ok(())
//! # }
//! ```

mod config;
mod debouncer;
mod events;
mod filter;
mod watcher;

#[cfg(feature = "hot-reload")]
pub mod livereload;

pub mod error_overlay;
pub mod inject;

pub use config::HotReloadConfig;
pub use debouncer::Debouncer;
pub use error_overlay::{ErrorOverlay, StackFrame};
pub use events::{ChangeType, FileChangeEvent};
pub use filter::FileFilter;
pub use inject::{InjectionConfig, create_injection_middleware, injection_middleware};
pub use watcher::{FileWatcher, FileWatcherBuilder, WatchConfig, WatchError};

#[cfg(feature = "hot-reload")]
pub use livereload::{LiveReloadServer, ReloadMessage};

/// Enhanced LiveReload client JavaScript with error overlay support
pub const CLIENT_SCRIPT: &str = include_str!("client.js");

/// Legacy LiveReload client (basic version)
pub const LIVERELOAD_SCRIPT: &str = include_str!("livereload.js");
