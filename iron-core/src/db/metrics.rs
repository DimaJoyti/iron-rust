//! Performance monitoring and metrics collection for database operations

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use sqlx::PgPool;

/// Connection pool health metrics
#[derive(Debug, Clone)]
pub struct PoolMetrics {
    /// Current number of active connections
    pub active_connections: u32,
    /// Current number of idle connections
    pub idle_connections: u32,
    /// Total connections (active + idle)
    pub total_connections: u32,
    /// Connection pool utilization (0.0 - 1.0)
    pub utilization: f64,
    /// Average connection acquisition time (milliseconds)
    pub avg_acquire_time_ms: f64,
}

impl PoolMetrics {
    /// Collect current metrics from connection pool
    pub fn collect(pool: &PgPool) -> Self {
        let pool_size = pool.size();
        let idle = pool.num_idle();
        let active = pool_size.saturating_sub(idle as u32);

        let max_connections = pool.options().get_max_connections();
        let utilization = pool_size as f64 / max_connections as f64;

        Self {
            active_connections: active,
            idle_connections: idle as u32,
            total_connections: pool_size,
            utilization,
            avg_acquire_time_ms: 0.0, // Updated by tracker
        }
    }

    /// Check if pool is under pressure (>80% utilization)
    pub fn is_under_pressure(&self) -> bool {
        self.utilization > 0.8
    }

    /// Check if pool is healthy (adequate idle connections)
    pub fn is_healthy(&self) -> bool {
        self.idle_connections > 0 && !self.is_under_pressure()
    }
}

/// Query execution metrics and performance tracking
#[derive(Debug, Clone)]
pub struct QueryMetrics {
    inner: Arc<QueryMetricsInner>,
}

#[derive(Debug)]
struct QueryMetricsInner {
    total_queries: AtomicU64,
    slow_queries: AtomicU64,
    failed_queries: AtomicU64,
    total_execution_time_ms: AtomicU64,
}

impl QueryMetrics {
    /// Create new query metrics tracker
    pub fn new() -> Self {
        Self {
            inner: Arc::new(QueryMetricsInner {
                total_queries: AtomicU64::new(0),
                slow_queries: AtomicU64::new(0),
                failed_queries: AtomicU64::new(0),
                total_execution_time_ms: AtomicU64::new(0),
            }),
        }
    }

    /// Record successful query execution
    pub fn record_query(&self, duration: Duration, slow_threshold_ms: u64) {
        let duration_ms = duration.as_millis() as u64;

        self.inner.total_queries.fetch_add(1, Ordering::Relaxed);
        self.inner.total_execution_time_ms.fetch_add(duration_ms, Ordering::Relaxed);

        if duration_ms > slow_threshold_ms {
            self.inner.slow_queries.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Record query failure
    pub fn record_failure(&self) {
        self.inner.total_queries.fetch_add(1, Ordering::Relaxed);
        self.inner.failed_queries.fetch_add(1, Ordering::Relaxed);
    }

    /// Get total query count
    pub fn total_queries(&self) -> u64 {
        self.inner.total_queries.load(Ordering::Relaxed)
    }

    /// Get slow query count
    pub fn slow_queries(&self) -> u64 {
        self.inner.slow_queries.load(Ordering::Relaxed)
    }

    /// Get failed query count
    pub fn failed_queries(&self) -> u64 {
        self.inner.failed_queries.load(Ordering::Relaxed)
    }

    /// Get average query execution time in milliseconds
    pub fn avg_execution_time_ms(&self) -> f64 {
        let total = self.inner.total_queries.load(Ordering::Relaxed);
        if total == 0 {
            return 0.0;
        }

        let total_time = self.inner.total_execution_time_ms.load(Ordering::Relaxed);
        total_time as f64 / total as f64
    }

    /// Get query success rate (0.0 - 1.0)
    pub fn success_rate(&self) -> f64 {
        let total = self.inner.total_queries.load(Ordering::Relaxed);
        if total == 0 {
            return 1.0;
        }

        let failed = self.inner.failed_queries.load(Ordering::Relaxed);
        1.0 - (failed as f64 / total as f64)
    }

    /// Get slow query percentage
    pub fn slow_query_percentage(&self) -> f64 {
        let total = self.inner.total_queries.load(Ordering::Relaxed);
        if total == 0 {
            return 0.0;
        }

        let slow = self.inner.slow_queries.load(Ordering::Relaxed);
        (slow as f64 / total as f64) * 100.0
    }

    /// Reset all metrics (useful for testing or periodic resets)
    pub fn reset(&self) {
        self.inner.total_queries.store(0, Ordering::Relaxed);
        self.inner.slow_queries.store(0, Ordering::Relaxed);
        self.inner.failed_queries.store(0, Ordering::Relaxed);
        self.inner.total_execution_time_ms.store(0, Ordering::Relaxed);
    }

    /// Print metrics summary
    pub fn summary(&self) -> String {
        format!(
            "Queries: {} total, {} slow ({:.2}%), {} failed ({:.2}% success), avg time: {:.2}ms",
            self.total_queries(),
            self.slow_queries(),
            self.slow_query_percentage(),
            self.failed_queries(),
            self.success_rate() * 100.0,
            self.avg_execution_time_ms()
        )
    }
}

impl Default for QueryMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Query execution tracker with automatic timing and metrics
pub struct QueryTracker {
    metrics: QueryMetrics,
    slow_threshold_ms: u64,
    start: Instant,
}

impl QueryTracker {
    /// Start tracking a query execution
    pub fn start(metrics: QueryMetrics, slow_threshold_ms: u64) -> Self {
        Self {
            metrics,
            slow_threshold_ms,
            start: Instant::now(),
        }
    }

    /// Complete query tracking and record success
    pub fn finish(self) {
        let duration = self.start.elapsed();
        self.metrics.record_query(duration, self.slow_threshold_ms);
    }

    /// Complete query tracking and record failure
    pub fn fail(self) {
        self.metrics.record_failure();
    }

    /// Get elapsed time so far
    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
}

/// Monitoring configuration
#[derive(Debug, Clone)]
pub struct MonitoringConfig {
    /// Enable metrics collection
    pub enabled: bool,
    /// Slow query threshold in milliseconds
    pub slow_query_threshold_ms: u64,
    /// Log slow queries to console
    pub log_slow_queries: bool,
    /// Log failed queries to console
    pub log_failed_queries: bool,
}

impl Default for MonitoringConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            slow_query_threshold_ms: 500,
            log_slow_queries: true,
            log_failed_queries: true,
        }
    }
}

impl MonitoringConfig {
    /// Development monitoring (verbose logging)
    pub fn development() -> Self {
        Self {
            enabled: true,
            slow_query_threshold_ms: 100,
            log_slow_queries: true,
            log_failed_queries: true,
        }
    }

    /// Production monitoring (critical issues only)
    pub fn production() -> Self {
        Self {
            enabled: true,
            slow_query_threshold_ms: 500,
            log_slow_queries: true,
            log_failed_queries: true,
        }
    }

    /// Disable monitoring
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            slow_query_threshold_ms: u64::MAX,
            log_slow_queries: false,
            log_failed_queries: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_metrics_tracking() {
        let metrics = QueryMetrics::new();

        // Record some queries
        metrics.record_query(Duration::from_millis(50), 100);
        metrics.record_query(Duration::from_millis(150), 100);
        metrics.record_query(Duration::from_millis(200), 100);

        assert_eq!(metrics.total_queries(), 3);
        assert_eq!(metrics.slow_queries(), 2);
        assert_eq!(metrics.failed_queries(), 0);
        assert!(metrics.avg_execution_time_ms() > 0.0);
    }

    #[test]
    fn test_query_failure_tracking() {
        let metrics = QueryMetrics::new();

        metrics.record_query(Duration::from_millis(50), 100);
        metrics.record_failure();

        assert_eq!(metrics.total_queries(), 2);
        assert_eq!(metrics.failed_queries(), 1);
        assert_eq!(metrics.success_rate(), 0.5);
    }

    #[test]
    fn test_metrics_reset() {
        let metrics = QueryMetrics::new();

        metrics.record_query(Duration::from_millis(50), 100);
        assert_eq!(metrics.total_queries(), 1);

        metrics.reset();
        assert_eq!(metrics.total_queries(), 0);
    }
}
