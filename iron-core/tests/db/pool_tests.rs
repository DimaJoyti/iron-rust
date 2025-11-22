//! Connection pool tests

use iron_core::db::pool::{create_pool, PoolConfig};
use iron_core::db::config::DbConfig;

#[tokio::test]
async fn test_pool_creation_development() {
    dotenvy::from_filename(".env.test").ok();
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://test:test@localhost:5433/iron_test".to_string());

    let config = DbConfig {
        url: db_url,
        ..Default::default()
    };

    let pool = create_pool(&config)
        .await
        .expect("Failed to create pool");

    // Verify pool works
    let row: (i32,) = sqlx::query_as("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("Health check failed");

    assert_eq!(row.0, 1);
    pool.close().await;
}

#[tokio::test]
async fn test_pool_creation_testing() {
    dotenvy::from_filename(".env.test").ok();
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://test:test@localhost:5433/iron_test".to_string());

    let config = DbConfig {
        url: db_url,
        ..Default::default()
    };

    let pool = create_pool(&config)
        .await
        .expect("Failed to create pool");

    let row: (i32,) = sqlx::query_as("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("Health check failed");

    assert_eq!(row.0, 1);
    pool.close().await;
}

#[tokio::test]
async fn test_pool_concurrent_connections() {
    dotenvy::from_filename(".env.test").ok();
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://test:test@localhost:5433/iron_test".to_string());

    let config = DbConfig {
        url: db_url,
        ..Default::default()
    };

    let pool = create_pool(&config)
        .await
        .expect("Failed to create pool");

    // Spawn multiple concurrent queries
    let mut handles = vec![];

    for i in 0..5 {
        let pool_clone = pool.clone();
        let handle = tokio::spawn(async move {
            let row: (i32,) = sqlx::query_as("SELECT $1")
                .bind(i)
                .fetch_one(&pool_clone)
                .await
                .unwrap();
            row.0
        });
        handles.push(handle);
    }

    // Wait for all queries
    for (i, handle) in handles.into_iter().enumerate() {
        let result = handle.await.expect("Task failed");
        assert_eq!(result, i as i32);
    }

    pool.close().await;
}

#[tokio::test]
async fn test_pool_connection_limit() {
    dotenvy::from_filename(".env.test").ok();
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://test:test@localhost:5433/iron_test".to_string());

    let db_config = DbConfig {
        url: db_url,
        max_connections: 5,
        min_connections: 1,
        ..Default::default()
    };
    let max_conn = db_config.max_connections;

    let pool = create_pool(&db_config)
        .await
        .expect("Failed to create pool");

    // Acquire all connections
    let mut connections = vec![];
    for _ in 0..max_conn {
        let conn = pool.acquire().await.expect("Failed to acquire connection");
        connections.push(conn);
    }

    // Try to acquire one more (should timeout quickly)
    let result = tokio::time::timeout(
        tokio::time::Duration::from_millis(100),
        pool.acquire()
    ).await;

    assert!(result.is_err(), "Should timeout when pool exhausted");

    // Release connections
    drop(connections);
    pool.close().await;
}

#[test]
fn test_pool_config_defaults() {
    let dev = PoolConfig::development();
    assert_eq!(dev.max_connections, 10);
    assert_eq!(dev.min_connections, 2);

    let prod = PoolConfig::production();
    assert_eq!(prod.max_connections, 50);
    assert_eq!(prod.min_connections, 5);
    assert!(prod.prepared_statements);

    let test = PoolConfig::testing();
    assert_eq!(test.max_connections, 5);
    assert_eq!(test.min_connections, 1);
}

#[test]
fn test_pool_config_auto_tune() {
    let config = PoolConfig::development().auto_tune_for_system();

    assert!(config.min_connections >= 2);
    assert!(config.max_connections <= 100);
    assert!(config.min_connections < config.max_connections);
}

#[test]
fn test_pool_config_high_concurrency() {
    let config = PoolConfig::production().high_concurrency();

    assert!(config.max_connections >= 100);
    assert_eq!(config.idle_timeout_secs, 300);
}

#[test]
fn test_pool_config_low_latency() {
    let config = PoolConfig::production().low_latency();

    assert!(config.min_connections >= 5);
    assert_eq!(config.max_lifetime_secs, 3600);
    assert!(config.prepared_statements);
}

#[tokio::test]
async fn test_pool_reconnection_after_close() {
    dotenvy::from_filename(".env.test").ok();
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://test:test@localhost:5433/iron_test".to_string());

    let config = DbConfig {
        url: db_url.clone(),
        ..Default::default()
    };

    let pool = create_pool(&config)
        .await
        .expect("Failed to create pool");

    pool.close().await;

    // Create new pool after close
    let config2 = DbConfig {
        url: db_url,
        ..Default::default()
    };

    let pool2 = create_pool(&config2)
        .await
        .expect("Failed to recreate pool");

    let row: (i32,) = sqlx::query_as("SELECT 1")
        .fetch_one(&pool2)
        .await
        .expect("Health check failed");

    assert_eq!(row.0, 1);
    pool2.close().await;
}
