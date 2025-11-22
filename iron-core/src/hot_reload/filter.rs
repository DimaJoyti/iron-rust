//! File pattern filtering for watch events

use std::path::Path;

/// Filter for file patterns and paths
#[derive(Debug, Clone)]
pub struct FileFilter {
    /// Patterns to watch (e.g., "*.rs", "*.toml")
    watch_patterns: Vec<String>,
    /// Patterns to ignore (e.g., "target", ".git")
    ignore_patterns: Vec<String>,
}

impl Default for FileFilter {
    fn default() -> Self {
        Self::new()
            .watch_patterns(&["*.rs", "*.toml", "*.css", "*.js", "*.html"])
            .ignore_patterns(&[
                "target",
                ".git",
                "node_modules",
                ".cargo",
                "dist",
                "build",
            ])
    }
}

impl FileFilter {
    /// Create a new file filter with no patterns
    pub fn new() -> Self {
        Self {
            watch_patterns: Vec::new(),
            ignore_patterns: Vec::new(),
        }
    }

    /// Set patterns to watch
    pub fn watch_patterns(mut self, patterns: &[&str]) -> Self {
        self.watch_patterns = patterns.iter().map(|s| s.to_string()).collect();
        self
    }

    /// Set patterns to ignore
    pub fn ignore_patterns(mut self, patterns: &[&str]) -> Self {
        self.ignore_patterns = patterns.iter().map(|s| s.to_string()).collect();
        self
    }

    /// Add a watch pattern
    pub fn add_watch_pattern(&mut self, pattern: &str) {
        self.watch_patterns.push(pattern.to_string());
    }

    /// Add an ignore pattern
    pub fn add_ignore_pattern(&mut self, pattern: &str) {
        self.ignore_patterns.push(pattern.to_string());
    }

    /// Check if a path should be watched
    pub fn should_watch(&self, path: &Path) -> bool {
        // First check if path should be ignored
        if self.should_ignore(path) {
            return false;
        }

        // If no watch patterns, accept all non-ignored paths
        if self.watch_patterns.is_empty() {
            return true;
        }

        // Check if path matches any watch pattern
        self.matches_patterns(path, &self.watch_patterns)
    }

    /// Check if a path should be ignored
    pub fn should_ignore(&self, path: &Path) -> bool {
        self.matches_patterns(path, &self.ignore_patterns)
    }

    /// Check if path matches any of the given patterns
    fn matches_patterns(&self, path: &Path, patterns: &[String]) -> bool {
        let path_str = path.to_string_lossy();

        for pattern in patterns {
            if self.matches_pattern(&path_str, pattern) {
                return true;
            }
        }

        false
    }

    /// Check if a path matches a single pattern
    /// Uses simple glob-like matching without regex for performance
    fn matches_pattern(&self, path: &str, pattern: &str) -> bool {
        // Handle wildcard patterns
        if pattern.starts_with('*') {
            let suffix = &pattern[1..];
            return path.ends_with(suffix);
        }

        if pattern.ends_with('*') {
            let prefix = &pattern[..pattern.len() - 1];
            return path.starts_with(prefix);
        }

        // Check if path contains the pattern (for directory names)
        path.contains(pattern)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_filter() {
        let filter = FileFilter::default();

        // Should watch Rust files
        assert!(filter.should_watch(Path::new("src/main.rs")));
        assert!(filter.should_watch(Path::new("Cargo.toml")));

        // Should ignore build directories
        assert!(!filter.should_watch(Path::new("target/debug/main")));
        assert!(!filter.should_watch(Path::new(".git/config")));
        assert!(!filter.should_watch(Path::new("node_modules/package.json")));
    }

    #[test]
    fn test_wildcard_patterns() {
        let filter = FileFilter::new().watch_patterns(&["*.rs", "*.toml"]);

        assert!(filter.should_watch(Path::new("main.rs")));
        assert!(filter.should_watch(Path::new("Cargo.toml")));
        assert!(!filter.should_watch(Path::new("README.md")));
    }

    #[test]
    fn test_ignore_patterns() {
        let filter = FileFilter::new()
            .watch_patterns(&["*.rs"])
            .ignore_patterns(&["target", ".git"]);

        assert!(filter.should_watch(Path::new("src/main.rs")));
        assert!(!filter.should_watch(Path::new("target/debug/main.rs")));
        assert!(!filter.should_watch(Path::new(".git/hooks/pre-commit")));
    }

    #[test]
    fn test_empty_watch_patterns() {
        let filter = FileFilter::new().ignore_patterns(&["target"]);

        // Should accept any path not in ignore list
        assert!(filter.should_watch(Path::new("src/main.rs")));
        assert!(filter.should_watch(Path::new("README.md")));
        assert!(!filter.should_watch(Path::new("target/debug/main")));
    }

    #[test]
    fn test_add_patterns() {
        let mut filter = FileFilter::new();
        filter.add_watch_pattern("*.rs");
        filter.add_ignore_pattern("target");

        assert!(filter.should_watch(Path::new("main.rs")));
        assert!(!filter.should_watch(Path::new("target/main.rs")));
    }

    #[test]
    fn test_complex_paths() {
        let filter = FileFilter::default();

        assert!(filter.should_watch(Path::new("src/hot_reload/watcher.rs")));
        assert!(filter.should_watch(Path::new("./src/main.rs")));
        assert!(!filter.should_watch(Path::new("./target/debug/deps/main.rs")));
    }

    #[test]
    fn test_css_and_js_files() {
        let filter = FileFilter::default();

        assert!(filter.should_watch(Path::new("styles/main.css")));
        assert!(filter.should_watch(Path::new("scripts/app.js")));
        assert!(filter.should_watch(Path::new("index.html")));
    }
}
