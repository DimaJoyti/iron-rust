//! Connection tests

use super::test_utils::*;
use sqlx::Row;

#[tokio::test]
async fn test_pool_health_check() {
    let pool = get_test_pool().await;

    let row = sqlx::query("SELECT 1 as value")
        .fetch_one(pool)
        .await
        .expect("Health check failed");

    let value: i32 = row.get("value");
    assert_eq!(value, 1);
}

#[tokio::test]
async fn test_multiple_sequential_queries() {
    let pool = get_test_pool().await;

    for i in 1..=10 {
        let row: (i32,) = sqlx::query_as("SELECT $1")
            .bind(i)
            .fetch_one(pool)
            .await
            .expect("Query failed");

        assert_eq!(row.0, i);
    }
}

#[tokio::test]
async fn test_concurrent_queries() {
    let pool = get_test_pool().await;
    let mut handles = vec![];

    for i in 0..10 {
        let pool_ref = pool;
        let handle = tokio::spawn(async move {
            let row: (i32,) = sqlx::query_as("SELECT $1")
                .bind(i)
                .fetch_one(pool_ref)
                .await
                .unwrap();
            row.0
        });
        handles.push(handle);
    }

    for (i, handle) in handles.into_iter().enumerate() {
        let result = handle.await.expect("Task panicked");
        assert_eq!(result, i as i32);
    }
}

#[tokio::test]
async fn test_connection_acquire_release() {
    let pool = get_test_pool().await;

    // Acquire connection
    let mut conn = pool.acquire().await.expect("Failed to acquire");

    // Use connection
    let row: (i32,) = sqlx::query_as("SELECT 1")
        .fetch_one(&mut *conn)
        .await
        .expect("Query failed");

    assert_eq!(row.0, 1);

    // Release happens on drop
    drop(conn);

    // Verify we can acquire again
    let mut conn2 = pool.acquire().await.expect("Failed to reacquire");
    let row2: (i32,) = sqlx::query_as("SELECT 2")
        .fetch_one(&mut *conn2)
        .await
        .expect("Query failed");

    assert_eq!(row2.0, 2);
}

#[tokio::test]
async fn test_prepared_statement_execution() {
    let pool = get_test_pool().await;

    // Execute same query multiple times (should use prepared statement cache)
    for i in 1..=5 {
        let row: (i32,) = sqlx::query_as("SELECT $1::int + $2::int")
            .bind(i)
            .bind(10)
            .fetch_one(pool)
            .await
            .expect("Query failed");

        assert_eq!(row.0, i + 10);
    }
}

#[tokio::test]
async fn test_query_timeout() {
    let pool = get_test_pool().await;

    // Query that should complete quickly
    let result = tokio::time::timeout(
        tokio::time::Duration::from_secs(1),
        sqlx::query("SELECT pg_sleep(0.1)").execute(pool)
    ).await;

    assert!(result.is_ok(), "Query should complete within timeout");
}

#[tokio::test]
async fn test_connection_pooling_reuse() {
    let pool = get_test_pool().await;

    // Get connection ID
    let row1: (i32,) = sqlx::query_as("SELECT pg_backend_pid()")
        .fetch_one(pool)
        .await
        .expect("Failed to get backend PID");

    let pid1 = row1.0;

    // Execute another query (might reuse connection)
    let row2: (i32,) = sqlx::query_as("SELECT pg_backend_pid()")
        .fetch_one(pool)
        .await
        .expect("Failed to get backend PID");

    let pid2 = row2.0;

    // PIDs might be same or different depending on pool state
    // Just verify both are valid positive integers
    assert!(pid1 > 0);
    assert!(pid2 > 0);
}

#[tokio::test]
async fn test_database_version_query() {
    let pool = get_test_pool().await;

    let row: (String,) = sqlx::query_as("SELECT version()")
        .fetch_one(pool)
        .await
        .expect("Failed to get version");

    assert!(row.0.contains("PostgreSQL"), "Should be PostgreSQL database");
}

#[tokio::test]
async fn test_current_database_name() {
    let pool = get_test_pool().await;

    let row: (String,) = sqlx::query_as("SELECT current_database()")
        .fetch_one(pool)
        .await
        .expect("Failed to get database name");

    assert_eq!(row.0, "iron_test");
}

#[tokio::test]
async fn test_connection_error_handling() {
    dotenvy::from_filename(".env.test").ok();

    // Try to connect to non-existent database
    let result = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(2))
        .connect("postgres://test:test@localhost:5433/nonexistent")
        .await;

    assert!(result.is_err(), "Should fail to connect to nonexistent database");
}
