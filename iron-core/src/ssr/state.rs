//! Server state management for SSR
//!
//! Provides shared state across SSR requests including:
//! - Leptos options
//! - SSR configuration
//! - Optional database pool

use crate::db::Pool;
use crate::ssr::SsrConfig;
use leptos::LeptosOptions;
use std::sync::Arc;

/// Server state shared across SSR requests
#[derive(Clone)]
pub struct SsrState {
    /// Leptos rendering options
    pub leptos_options: LeptosOptions,

    /// SSR configuration
    pub ssr_config: SsrConfig,

    /// Optional database pool
    pub db_pool: Option<Arc<Pool>>,
}

impl SsrState {
    /// Create new SSR state
    pub fn new(ssr_config: SsrConfig) -> Self {
        let leptos_options = ssr_config.to_leptos_options();
        Self {
            leptos_options,
            ssr_config,
            db_pool: None,
        }
    }

    /// Create SSR state with database pool
    pub fn with_db(ssr_config: SsrConfig, db_pool: Pool) -> Self {
        let leptos_options = ssr_config.to_leptos_options();
        Self {
            leptos_options,
            ssr_config,
            db_pool: Some(Arc::new(db_pool)),
        }
    }

    /// Get database pool reference
    pub fn db(&self) -> Option<&Pool> {
        self.db_pool.as_deref()
    }

    /// Check if running in development mode
    pub fn is_dev(&self) -> bool {
        self.ssr_config.is_dev()
    }

    /// Get site root path as string
    pub fn site_root(&self) -> &str {
        &self.leptos_options.site_root
    }

    /// Get package directory path as string
    pub fn site_pkg_dir(&self) -> &str {
        &self.leptos_options.site_pkg_dir
    }
}

impl std::fmt::Debug for SsrState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SsrState")
            .field("ssr_config", &self.ssr_config)
            .field("has_db", &self.db_pool.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_state() {
        let config = SsrConfig::development();
        let state = SsrState::new(config.clone());

        assert!(state.is_dev());
        assert!(state.db().is_none());
        assert_eq!(state.site_root(), "target/site");
    }

    #[test]
    fn test_state_clone() {
        let config = SsrConfig::development();
        let state1 = SsrState::new(config);
        let state2 = state1.clone();

        assert_eq!(state1.site_root(), state2.site_root());
        assert_eq!(state1.is_dev(), state2.is_dev());
    }
}
