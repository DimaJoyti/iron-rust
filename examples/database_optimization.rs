//! Database optimization examples for Iron framework
//!
//! Demonstrates connection pooling, query optimization, and monitoring.

use iron_core::db::{
    create_pool, Environment, MonitoringConfig, PoolMetrics, PoolOptions, QueryBuilder,
    QueryMetrics, QueryTracker,
};
use sqlx::{FromRow, PgPool};

#[derive(Debug, FromRow)]
struct User {
    id: i32,
    username: String,
    email: String,
}

#[derive(Debug, FromRow)]
struct Post {
    id: i32,
    user_id: i32,
    title: String,
    content: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load DATABASE_URL from environment
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://localhost/iron_dev".to_string());

    println!("🔧 Database Optimization Examples\n");

    // Example 1: Basic pool setup with auto-tuning
    example_1_basic_pool(&database_url).await?;

    // Example 2: Environment-specific configuration
    example_2_environment_configs(&database_url).await?;

    // Example 3: Performance monitoring
    example_3_performance_monitoring(&database_url).await?;

    // Example 4: Query optimization (N+1 prevention)
    example_4_query_optimization(&database_url).await?;

    // Example 5: Batch operations
    example_5_batch_operations(&database_url).await?;

    Ok(())
}

/// Example 1: Basic pool with auto-tuning
async fn example_1_basic_pool(db_url: &str) -> anyhow::Result<()> {
    println!("📌 Example 1: Basic Pool with Auto-Tuning");

    let pool = PoolOptions::new(db_url, Environment::Production)
        .auto_tune() // Size based on CPU cores
        .build()
        .await?;

    println!("✅ Pool created with auto-tuned configuration");
    println!("   Max connections: {}", pool.options().get_max_connections());
    println!();

    Ok(())
}

/// Example 2: Environment-specific configurations
async fn example_2_environment_configs(db_url: &str) -> anyhow::Result<()> {
    println!("📌 Example 2: Environment-Specific Configurations");

    // Development: verbose logging, lower limits
    let _dev_pool = PoolOptions::new(db_url, Environment::Development)
        .build()
        .await?;
    println!("✅ Development pool: max 10 connections, slow query threshold 100ms");

    // Production: optimized for performance
    let _prod_pool = PoolOptions::new(db_url, Environment::Production)
        .auto_tune()
        .high_concurrency() // For high-traffic scenarios
        .build()
        .await?;
    println!("✅ Production pool: auto-tuned with high concurrency settings");

    // Testing: minimal connections
    let _test_pool = PoolOptions::new(db_url, Environment::Testing)
        .build()
        .await?;
    println!("✅ Testing pool: max 5 connections, fast teardown");
    println!();

    Ok(())
}

/// Example 3: Performance monitoring
async fn example_3_performance_monitoring(db_url: &str) -> anyhow::Result<()> {
    println!("📌 Example 3: Performance Monitoring");

    let pool = PoolOptions::new(db_url, Environment::Production)
        .auto_tune()
        .build()
        .await?;

    // Initialize monitoring
    let metrics = QueryMetrics::new();
    let monitoring_config = MonitoringConfig::production();

    // Execute some queries
    for i in 1..=10 {
        let tracker = QueryTracker::start(metrics.clone(), monitoring_config.slow_query_threshold_ms);

        // Simulate query execution
        let result = sqlx::query("SELECT $1 as value")
            .bind(i)
            .fetch_one(&pool)
            .await;

        match result {
            Ok(_) => tracker.finish(),
            Err(_) => tracker.fail(),
        }
    }

    // Display metrics
    println!("📊 Query Metrics:");
    println!("   Total queries: {}", metrics.total_queries());
    println!("   Slow queries: {}", metrics.slow_queries());
    println!("   Failed queries: {}", metrics.failed_queries());
    println!("   Avg execution time: {:.2}ms", metrics.avg_execution_time_ms());
    println!("   Success rate: {:.2}%", metrics.success_rate() * 100.0);

    // Pool health metrics
    let pool_metrics = PoolMetrics::collect(&pool);
    println!("\n📊 Pool Metrics:");
    println!("   Active connections: {}", pool_metrics.active_connections);
    println!("   Idle connections: {}", pool_metrics.idle_connections);
    println!("   Utilization: {:.1}%", pool_metrics.utilization * 100.0);
    println!("   Healthy: {}", pool_metrics.is_healthy());
    println!();

    Ok(())
}

/// Example 4: Query optimization (preventing N+1)
async fn example_4_query_optimization(db_url: &str) -> anyhow::Result<()> {
    println!("📌 Example 4: Query Optimization (N+1 Prevention)");

    let pool = PoolOptions::new(db_url, Environment::Production)
        .build()
        .await?;

    let query_builder = QueryBuilder::new(pool.clone());

    // Simulate: Load users and their posts
    // This would normally be a database with actual data

    // Bad approach (N+1):
    println!("❌ Bad approach: N+1 queries");
    println!("   SELECT * FROM users");
    println!("   SELECT * FROM posts WHERE user_id = $1  -- repeated N times");

    // Good approach (batch loading):
    println!("\n✅ Good approach: Batch loading");
    println!("   SELECT * FROM users");
    println!("   SELECT * FROM posts WHERE user_id = ANY($1)  -- single query");

    // Example batch load
    let user_ids = vec![1, 2, 3, 4, 5];

    // This would execute a single query for all user_ids
    // let posts = query_builder
    //     .load_by_ids("posts", "user_id", &user_ids, "id, user_id, title, content")
    //     .await?;

    println!("\n   Reduced queries from 1 + N to 2 total");
    println!();

    Ok(())
}

/// Example 5: Batch operations
async fn example_5_batch_operations(db_url: &str) -> anyhow::Result<()> {
    println!("📌 Example 5: Batch Operations");

    let pool = PoolOptions::new(db_url, Environment::Production)
        .build()
        .await?;

    let query_builder = QueryBuilder::new(pool);

    // Simulate batch insert
    let users = vec![
        ("alice", "alice@example.com"),
        ("bob", "bob@example.com"),
        ("charlie", "charlie@example.com"),
    ];

    println!("✅ Batch insert: {} users in single operation", users.len());
    println!("   INSERT INTO users (username, email) VALUES");
    println!("   ($1, $2), ($3, $4), ($5, $6)");
    println!("\n   More efficient than {} individual INSERT statements", users.len());
    println!();

    // In production, you would execute:
    // let inserted = query_builder.batch_insert(
    //     "users",
    //     &["username", "email"],
    //     100,  // batch size
    //     |query, (username, email)| {
    //         query.bind(username).bind(email)
    //     },
    //     users
    // ).await?;

    Ok(())
}
