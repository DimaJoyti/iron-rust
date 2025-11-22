//! Hot reload configuration

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

/// Default WebSocket port for LiveReload
pub const DEFAULT_LIVERELOAD_PORT: u16 = 3001;

/// Default debounce duration in milliseconds
pub const DEFAULT_DEBOUNCE_MS: u64 = 300;

/// Hot reload configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotReloadConfig {
    /// Enable hot reload (default: true in dev mode)
    #[serde(default = "default_enabled")]
    pub enabled: bool,

    /// WebSocket server port
    #[serde(default = "default_websocket_port")]
    pub websocket_port: u16,

    /// Debounce duration in milliseconds
    #[serde(default = "default_debounce_ms")]
    pub debounce_ms: u64,

    /// Paths to watch for changes
    #[serde(default = "default_watch_paths")]
    pub watch_paths: Vec<PathBuf>,

    /// File patterns to ignore
    #[serde(default = "default_ignore_patterns")]
    pub ignore_patterns: Vec<String>,

    /// File patterns requiring full page reload
    #[serde(default = "default_full_reload_patterns")]
    pub full_reload_on: Vec<String>,
}

impl Default for HotReloadConfig {
    fn default() -> Self {
        Self {
            enabled: default_enabled(),
            websocket_port: default_websocket_port(),
            debounce_ms: default_debounce_ms(),
            watch_paths: default_watch_paths(),
            ignore_patterns: default_ignore_patterns(),
            full_reload_on: default_full_reload_patterns(),
        }
    }
}

impl HotReloadConfig {
    /// Create a new configuration with defaults
    pub fn new() -> Self {
        Self::default()
    }

    /// Set enabled state
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Set WebSocket port
    pub fn websocket_port(mut self, port: u16) -> Self {
        self.websocket_port = port;
        self
    }

    /// Set debounce duration in milliseconds
    pub fn debounce_ms(mut self, ms: u64) -> Self {
        self.debounce_ms = ms;
        self
    }

    /// Add watch path
    pub fn add_watch_path<P: Into<PathBuf>>(mut self, path: P) -> Self {
        self.watch_paths.push(path.into());
        self
    }

    /// Set watch paths
    pub fn watch_paths(mut self, paths: Vec<PathBuf>) -> Self {
        self.watch_paths = paths;
        self
    }

    /// Add ignore pattern
    pub fn add_ignore_pattern<S: Into<String>>(mut self, pattern: S) -> Self {
        self.ignore_patterns.push(pattern.into());
        self
    }

    /// Set ignore patterns
    pub fn ignore_patterns(mut self, patterns: Vec<String>) -> Self {
        self.ignore_patterns = patterns;
        self
    }

    /// Add full reload pattern
    pub fn add_full_reload_pattern<S: Into<String>>(mut self, pattern: S) -> Self {
        self.full_reload_on.push(pattern.into());
        self
    }

    /// Set full reload patterns
    pub fn full_reload_patterns(mut self, patterns: Vec<String>) -> Self {
        self.full_reload_on = patterns;
        self
    }

    /// Get debounce duration
    pub fn debounce_duration(&self) -> Duration {
        Duration::from_millis(self.debounce_ms)
    }

    /// Check if a file pattern requires full reload
    pub fn requires_full_reload(&self, path: &str) -> bool {
        for pattern in &self.full_reload_on {
            if path.ends_with(pattern) || path.contains(pattern) {
                return true;
            }
        }
        false
    }

    /// Load from environment variables
    pub fn from_env() -> Self {
        let mut config = Self::default();

        if let Ok(enabled) = std::env::var("IRON_HOT_RELOAD") {
            config.enabled = enabled.parse().unwrap_or(true);
        }

        if let Ok(port) = std::env::var("IRON_LIVERELOAD_PORT") {
            if let Ok(port_num) = port.parse() {
                config.websocket_port = port_num;
            }
        }

        if let Ok(debounce) = std::env::var("IRON_DEBOUNCE_MS") {
            if let Ok(ms) = debounce.parse() {
                config.debounce_ms = ms;
            }
        }

        config
    }

    /// Merge with environment variables
    pub fn merge_env(mut self) -> Self {
        if let Ok(enabled) = std::env::var("IRON_HOT_RELOAD") {
            if let Ok(val) = enabled.parse() {
                self.enabled = val;
            }
        }

        if let Ok(port) = std::env::var("IRON_LIVERELOAD_PORT") {
            if let Ok(port_num) = port.parse() {
                self.websocket_port = port_num;
            }
        }

        if let Ok(debounce) = std::env::var("IRON_DEBOUNCE_MS") {
            if let Ok(ms) = debounce.parse() {
                self.debounce_ms = ms;
            }
        }

        self
    }
}

// Default functions

fn default_enabled() -> bool {
    // Check environment first, default to true in debug builds
    std::env::var("IRON_HOT_RELOAD")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(cfg!(debug_assertions))
}

fn default_websocket_port() -> u16 {
    std::env::var("IRON_LIVERELOAD_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_LIVERELOAD_PORT)
}

fn default_debounce_ms() -> u64 {
    std::env::var("IRON_DEBOUNCE_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_DEBOUNCE_MS)
}

fn default_watch_paths() -> Vec<PathBuf> {
    vec![
        PathBuf::from("src"),
        PathBuf::from("static"),
        PathBuf::from("Cargo.toml"),
        PathBuf::from("iron.toml"),
    ]
}

fn default_ignore_patterns() -> Vec<String> {
    vec![
        "target".to_string(),
        ".git".to_string(),
        "node_modules".to_string(),
        "dist".to_string(),
        "build".to_string(),
        ".cargo".to_string(),
        "*.swp".to_string(),
        "*~".to_string(),
        ".DS_Store".to_string(),
        "*.tmp".to_string(),
    ]
}

fn default_full_reload_patterns() -> Vec<String> {
    vec![
        "Cargo.toml".to_string(),
        "iron.toml".to_string(),
        ".env".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = HotReloadConfig::default();
        assert_eq!(config.websocket_port, DEFAULT_LIVERELOAD_PORT);
        assert_eq!(config.debounce_ms, DEFAULT_DEBOUNCE_MS);
        assert!(!config.watch_paths.is_empty());
        assert!(!config.ignore_patterns.is_empty());
    }

    #[test]
    fn test_builder_pattern() {
        let config = HotReloadConfig::new()
            .websocket_port(4000)
            .debounce_ms(500)
            .enabled(false);

        assert_eq!(config.websocket_port, 4000);
        assert_eq!(config.debounce_ms, 500);
        assert!(!config.enabled);
    }

    #[test]
    fn test_debounce_duration() {
        let config = HotReloadConfig::new().debounce_ms(500);
        assert_eq!(config.debounce_duration(), Duration::from_millis(500));
    }

    #[test]
    fn test_requires_full_reload() {
        let config = HotReloadConfig::default();
        assert!(config.requires_full_reload("Cargo.toml"));
        assert!(config.requires_full_reload("./iron.toml"));
        assert!(config.requires_full_reload(".env"));
        assert!(!config.requires_full_reload("src/main.rs"));
    }

    #[test]
    fn test_add_patterns() {
        let config = HotReloadConfig::new()
            .add_watch_path("custom/path")
            .add_ignore_pattern("*.bak")
            .add_full_reload_pattern("*.config");

        assert!(config.watch_paths.contains(&PathBuf::from("custom/path")));
        assert!(config.ignore_patterns.contains(&"*.bak".to_string()));
        assert!(config.full_reload_on.contains(&"*.config".to_string()));
    }

    #[test]
    fn test_from_env() {
        std::env::set_var("IRON_HOT_RELOAD", "false");
        std::env::set_var("IRON_LIVERELOAD_PORT", "4001");
        std::env::set_var("IRON_DEBOUNCE_MS", "400");

        let config = HotReloadConfig::from_env();

        assert!(!config.enabled);
        assert_eq!(config.websocket_port, 4001);
        assert_eq!(config.debounce_ms, 400);

        // Cleanup
        std::env::remove_var("IRON_HOT_RELOAD");
        std::env::remove_var("IRON_LIVERELOAD_PORT");
        std::env::remove_var("IRON_DEBOUNCE_MS");
    }

    #[test]
    fn test_merge_env() {
        std::env::set_var("IRON_LIVERELOAD_PORT", "5000");

        let config = HotReloadConfig::new()
            .websocket_port(3001)
            .merge_env();

        assert_eq!(config.websocket_port, 5000);

        std::env::remove_var("IRON_LIVERELOAD_PORT");
    }
}
