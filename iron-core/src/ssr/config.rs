//! SSR configuration management
//!
//! Handles Leptos SSR configuration including:
//! - Site root and package directories
//! - Hot reload settings
//! - Development vs production modes

use leptos::LeptosOptions;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// SSR rendering mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SsrMode {
    /// Server-side rendering with hydration
    Ssr,
    /// Client-side rendering only
    Csr,
    /// Static site generation
    Ssg,
}

impl Default for SsrMode {
    fn default() -> Self {
        Self::Ssr
    }
}

/// SSR configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SsrConfig {
    /// Site root directory (public assets)
    #[serde(default = "default_site_root")]
    pub site_root: String,

    /// Package directory (JS/WASM outputs)
    #[serde(default = "default_site_pkg_dir")]
    pub site_pkg_dir: String,

    /// Hot reload port for development
    #[serde(default = "default_reload_port")]
    pub reload_port: u16,

    /// SSR mode
    #[serde(default)]
    pub mode: SsrMode,

    /// Enable hash-based routing (for SPA mode)
    #[serde(default)]
    pub hash_router: bool,

    /// Environment (dev or prod)
    #[serde(default = "default_env")]
    pub env: String,
}

impl SsrConfig {
    /// Create new SSR config with defaults
    pub fn new() -> Self {
        Self::default()
    }

    /// Create config for development
    pub fn development() -> Self {
        Self {
            env: "dev".to_string(),
            reload_port: 3001,
            ..Default::default()
        }
    }

    /// Create config for production
    pub fn production() -> Self {
        Self {
            env: "prod".to_string(),
            reload_port: 0, // No reload in prod
            ..Default::default()
        }
    }

    /// Check if running in development mode
    pub fn is_dev(&self) -> bool {
        self.env == "dev"
    }

    /// Check if SSR is enabled
    pub fn is_ssr(&self) -> bool {
        self.mode == SsrMode::Ssr
    }

    /// Get site root path
    pub fn site_root_path(&self) -> PathBuf {
        PathBuf::from(&self.site_root)
    }

    /// Get package directory path
    pub fn pkg_path(&self) -> PathBuf {
        PathBuf::from(&self.site_pkg_dir)
    }

    /// Convert to LeptosOptions
    pub fn to_leptos_options(&self) -> LeptosOptions {
        LeptosOptions::builder()
            .output_name("iron-app")
            .site_pkg_dir(&self.site_pkg_dir)
            .site_root(&self.site_root)
            .build()
    }
}

impl Default for SsrConfig {
    fn default() -> Self {
        Self {
            site_root: default_site_root(),
            site_pkg_dir: default_site_pkg_dir(),
            reload_port: default_reload_port(),
            mode: SsrMode::default(),
            hash_router: false,
            env: default_env(),
        }
    }
}

fn default_site_root() -> String {
    "target/site".to_string()
}

fn default_site_pkg_dir() -> String {
    "pkg".to_string()
}

fn default_reload_port() -> u16 {
    3001
}

fn default_env() -> String {
    "dev".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = SsrConfig::default();
        assert_eq!(config.site_root, "target/site");
        assert_eq!(config.site_pkg_dir, "pkg");
        assert_eq!(config.reload_port, 3001);
        assert_eq!(config.mode, SsrMode::Ssr);
        assert!(config.is_dev());
        assert!(config.is_ssr());
    }

    #[test]
    fn test_dev_config() {
        let config = SsrConfig::development();
        assert!(config.is_dev());
        assert_eq!(config.reload_port, 3001);
    }

    #[test]
    fn test_prod_config() {
        let config = SsrConfig::production();
        assert!(!config.is_dev());
        assert_eq!(config.reload_port, 0);
    }

    #[test]
    fn test_paths() {
        let config = SsrConfig::default();
        assert_eq!(config.site_root_path(), PathBuf::from("target/site"));
        assert_eq!(config.pkg_path(), PathBuf::from("pkg"));
    }
}
