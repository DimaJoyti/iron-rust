//! Connection pool management

use super::{config::DbConfig, error::DbError, DbResult};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;
use serde::{Deserialize, Serialize};

/// Type alias for PostgreSQL connection pool
pub type Pool = PgPool;

/// Environment presets for connection pool tuning
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    /// Development: relaxed limits, verbose logging
    Development,
    /// Production: optimized for performance and reliability
    Production,
    /// Testing: minimal connections, fast teardown
    Testing,
}

/// Connection pool configuration with environment-aware defaults
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolConfig {
    /// Minimum idle connections
    pub min_connections: u32,
    /// Maximum active connections
    pub max_connections: u32,
    /// Connection timeout in seconds
    pub connect_timeout_secs: u64,
    /// Idle connection timeout in seconds
    pub idle_timeout_secs: u64,
    /// Maximum connection lifetime in seconds
    pub max_lifetime_secs: u64,
    /// Enable prepared statement caching
    pub prepared_statements: bool,
}

impl PoolConfig {
    pub fn development() -> Self {
        Self {
            min_connections: 2,
            max_connections: 10,
            connect_timeout_secs: 30,
            idle_timeout_secs: 300,
            max_lifetime_secs: 1800,
            prepared_statements: true,
        }
    }

    pub fn production() -> Self {
        Self {
            min_connections: 5,
            max_connections: 50,
            connect_timeout_secs: 30,
            idle_timeout_secs: 600,
            max_lifetime_secs: 1800,
            prepared_statements: true,
        }
    }

    pub fn testing() -> Self {
        Self {
            min_connections: 1,
            max_connections: 5,
            connect_timeout_secs: 10,
            idle_timeout_secs: 30,
            max_lifetime_secs: 300,
            prepared_statements: false,
        }
    }

    pub fn auto_tune_for_system(mut self) -> Self {
        let cpu_cores = num_cpus::get() as u32;
        self.max_connections = (cpu_cores * 2 + cpu_cores).min(100);
        self.min_connections = (cpu_cores / 2).max(2);
        self
    }

    pub fn high_concurrency(mut self) -> Self {
        self.max_connections = self.max_connections.max(100);
        self.idle_timeout_secs = 300;
        self.max_lifetime_secs = 900;
        self
    }

    pub fn low_latency(mut self) -> Self {
        self.min_connections = (self.max_connections / 2).max(5);
        self.max_lifetime_secs = 3600;
        self.prepared_statements = true;
        self
    }
}

/// Convenience builder for creating connection pools
pub struct PoolOptions {
    config: PoolConfig,
    database_url: String,
}

impl PoolOptions {
    pub fn new(database_url: impl Into<String>, env: Environment) -> Self {
        let config = match env {
            Environment::Development => PoolConfig::development(),
            Environment::Production => PoolConfig::production(),
            Environment::Testing => PoolConfig::testing(),
        };

        Self {
            config,
            database_url: database_url.into(),
        }
    }

    pub fn auto_tune(mut self) -> Self {
        self.config = self.config.auto_tune_for_system();
        self
    }

    pub fn high_concurrency(mut self) -> Self {
        self.config = self.config.high_concurrency();
        self
    }

    pub fn low_latency(mut self) -> Self {
        self.config = self.config.low_latency();
        self
    }

    pub fn max_connections(mut self, max: u32) -> Self {
        self.config.max_connections = max;
        self
    }

    pub async fn build(self) -> Result<PgPool, sqlx::Error> {
        PgPoolOptions::new()
            .min_connections(self.config.min_connections)
            .max_connections(self.config.max_connections)
            .acquire_timeout(Duration::from_secs(self.config.connect_timeout_secs))
            .idle_timeout(Some(Duration::from_secs(self.config.idle_timeout_secs)))
            .max_lifetime(Some(Duration::from_secs(self.config.max_lifetime_secs)))
            .test_before_acquire(true)
            .connect(&self.database_url)
            .await
    }
}

/// Create a new database connection pool
pub async fn create_pool(config: &DbConfig) -> DbResult<Pool> {
    config
        .validate()
        .map_err(|e| DbError::Configuration(e))?;

    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(config.connect_timeout_duration())
        .idle_timeout(Some(config.idle_timeout_duration()))
        .max_lifetime(Some(config.max_lifetime_duration()))
        .connect(&config.url)
        .await
        .map_err(|e| DbError::Connection(e.to_string()))?;

    Ok(pool)
}

/// Check database connection health
pub async fn health_check(pool: &Pool) -> DbResult<()> {
    sqlx::query("SELECT 1")
        .execute(pool)
        .await
        .map_err(|e| DbError::Connection(format!("Health check failed: {}", e)))?;

    Ok(())
}

/// Gracefully close the connection pool
pub async fn graceful_shutdown(pool: Pool, timeout: Duration) {
    let shutdown = async {
        pool.close().await;
    };

    match tokio::time::timeout(timeout, shutdown).await {
        Ok(_) => {
            #[cfg(feature = "tracing")]
            tracing::info!("Database connection pool closed gracefully");
        }
        Err(_) => {
            #[cfg(feature = "tracing")]
            tracing::warn!("Database pool shutdown timed out after {:?}", timeout);
        }
    }
}

/// Pool statistics
#[derive(Debug, Clone)]
pub struct PoolStats {
    pub connections_in_use: usize,
    pub idle_connections: usize,
    pub total_connections: u32,
}

impl PoolStats {
    pub fn from_pool(pool: &Pool) -> Self {
        Self {
            connections_in_use: pool.size() as usize - pool.num_idle(),
            idle_connections: pool.num_idle(),
            total_connections: pool.size(),
        }
    }

    pub fn is_healthy(&self) -> bool {
        self.idle_connections > 0 || self.connections_in_use < self.total_connections as usize
    }

    pub fn utilization(&self) -> f64 {
        if self.total_connections == 0 {
            return 0.0;
        }
        (self.connections_in_use as f64 / self.total_connections as f64) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pool_stats_healthy() {
        let stats = PoolStats {
            connections_in_use: 5,
            idle_connections: 5,
            total_connections: 10,
        };
        assert!(stats.is_healthy());
        assert_eq!(stats.utilization(), 50.0);
    }

    #[test]
    fn test_pool_stats_at_capacity() {
        let stats = PoolStats {
            connections_in_use: 10,
            idle_connections: 0,
            total_connections: 10,
        };
        assert!(!stats.is_healthy());
        assert_eq!(stats.utilization(), 100.0);
    }
}
