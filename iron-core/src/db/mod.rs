//! Database module for Iron framework
//!
//! Provides SQLx integration with compile-time verified queries,
//! connection pooling, repository patterns, and error handling.

pub mod config;
pub mod error;
pub mod metrics;
pub mod pool;
pub mod query;
pub mod repository;

pub use config::DbConfig;
pub use error::{DbError, DbResult};
pub use metrics::{MonitoringConfig, PoolMetrics, QueryMetrics, QueryTracker};
pub use pool::{create_pool, health_check, Pool};
pub use repository::Repository;

/// Re-export commonly used sqlx types
pub use sqlx::{postgres::PgQueryResult, FromRow, PgPool, Postgres, Transaction};
