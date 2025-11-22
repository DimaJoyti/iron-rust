# Database Optimization Guide for Iron Framework

Complete guide for optimizing database connection pooling and query performance in Iron applications.

## Table of Contents

- [Connection Pool Configuration](#connection-pool-configuration)
- [Query Optimization Patterns](#query-optimization-patterns)
- [Performance Monitoring](#performance-monitoring)
- [Best Practices](#best-practices)
- [Troubleshooting](#troubleshooting)
- [Scaling Strategies](#scaling-strategies)

## Connection Pool Configuration

### Environment-Based Configuration

Iron provides three preset configurations optimized for different environments:

```rust
use iron_core::db::{PoolConfig, PoolOptions, Environment};

// Development: verbose logging, lower limits
let dev_pool = PoolOptions::new(database_url, Environment::Development)
    .build()
    .await?;

// Production: optimized for performance and reliability
let prod_pool = PoolOptions::new(database_url, Environment::Production)
    .build()
    .await?;

// Testing: minimal connections, fast teardown
let test_pool = PoolOptions::new(database_url, Environment::Testing)
    .build()
    .await?;
```

### Configuration Presets

| Parameter | Development | Production | Testing |
|-----------|-------------|------------|---------|
| min_connections | 2 | 5 | 1 |
| max_connections | 10 | 50 | 5 |
| connect_timeout | 30s | 30s | 10s |
| idle_timeout | 300s (5m) | 600s (10m) | 30s |
| max_lifetime | 1800s (30m) | 1800s (30m) | 300s (5m) |
| slow_query_threshold | 100ms | 500ms | 1000ms |
| prepared_statements | enabled | enabled | disabled |

### Auto-Tuning for Your System

Automatically size the pool based on CPU cores:

```rust
let pool = PoolOptions::new(database_url, Environment::Production)
    .auto_tune()  // Sizes pool based on CPU cores
    .build()
    .await?;
```

**Auto-Tune Formula:**
```
max_connections = (cpu_cores * 2) + cpu_cores
min_connections = cpu_cores / 2
```

For a 4-core system:
- max_connections = (4 * 2) + 4 = 12
- min_connections = 2

### Workload-Specific Optimization

#### High Concurrency

For applications with high concurrent request rates:

```rust
let pool = PoolOptions::new(database_url, Environment::Production)
    .auto_tune()
    .high_concurrency()  // Increase limits, tighter timeouts
    .build()
    .await?;
```

Changes:
- max_connections: increased to 100+
- acquire_timeout: 15s (fail fast under load)
- idle_timeout: 300s (recycle faster)
- max_lifetime: 900s (15m)

#### Low Latency

For applications requiring minimal query latency:

```rust
let pool = PoolOptions::new(database_url, Environment::Production)
    .auto_tune()
    .low_latency()  // Keep connections warm
    .build()
    .await?;
```

Changes:
- min_connections: 50% of max (always warm)
- max_lifetime: 3600s (1 hour, reduce reconnection overhead)
- prepared_statements: enforced

### Manual Configuration

Override specific settings:

```rust
let pool = PoolOptions::new(database_url, Environment::Production)
    .min_connections(10)
    .max_connections(100)
    .build()
    .await?;
```

### Workload-Based Recommendations

Use Little's Law to calculate optimal pool size:

```rust
use iron_core::db::pool::recommend_pool_config;

// For: 100 requests/sec, 50ms avg query time
let config = recommend_pool_config(
    50,   // avg query time (ms)
    100,  // requests per second
    Environment::Production
);

// Calculates: L = λW
// connections = 100 * 0.05 = 5
// + 20% buffer = 6 connections
```

## Query Optimization Patterns

### Preventing N+1 Queries

#### Bad: N+1 Query Pattern

```rust
// Bad: Executes 1 + N queries
let users = sqlx::query_as::<_, User>("SELECT * FROM users")
    .fetch_all(&pool)
    .await?;

for user in users {
    // N additional queries!
    let posts = sqlx::query_as::<_, Post>(
        "SELECT * FROM posts WHERE user_id = $1"
    )
    .bind(user.id)
    .fetch_all(&pool)
    .await?;
}
```

#### Good: Batch Loading

```rust
use iron_core::db::QueryBuilder;

let query_builder = QueryBuilder::new(pool);

// Load all user IDs
let user_ids: Vec<i32> = users.iter().map(|u| u.id).collect();

// Single query to load all posts
let posts: Vec<Post> = query_builder
    .load_by_ids("posts", "user_id", &user_ids, "id, user_id, title, content")
    .await?;

// Group posts by user_id in application
let posts_by_user = group_by_user_id(posts);
```

### Batch Insert Operations

```rust
let query_builder = QueryBuilder::new(pool);

let users = vec![
    ("alice", "alice@example.com"),
    ("bob", "bob@example.com"),
    ("charlie", "charlie@example.com"),
];

query_builder.batch_insert(
    "users",
    &["username", "email"],
    100,  // batch size (max 100 per query)
    |query, (username, email)| {
        query.bind(username).bind(email)
    },
    users
).await?;
```

### Prepared Statement Caching

Prepared statements are automatically cached when enabled:

```rust
// Automatically cached on production
let pool = PoolOptions::new(database_url, Environment::Production)
    .build()
    .await?;

// This query is prepared once and reused
for id in user_ids {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1"
    )
    .bind(id)
    .fetch_one(&pool)
    .await?;
}
```

### Efficient Pagination

#### Bad: OFFSET Pagination

```sql
-- Bad: Scans and discards 10,000 rows
SELECT * FROM users ORDER BY id LIMIT 100 OFFSET 10000;
```

#### Good: Cursor-Based Pagination

```sql
-- Good: Uses index, no scanning
SELECT * FROM users
WHERE id > $1
ORDER BY id
LIMIT 100;
```

Rust implementation:

```rust
#[derive(Deserialize)]
struct PaginationParams {
    cursor: Option<i32>,
    limit: i32,
}

async fn paginated_users(
    pool: &PgPool,
    params: PaginationParams,
) -> Result<Vec<User>, sqlx::Error> {
    let limit = params.limit.min(100); // Cap at 100

    let users = if let Some(cursor) = params.cursor {
        sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id > $1 ORDER BY id LIMIT $2"
        )
        .bind(cursor)
        .bind(limit)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, User>(
            "SELECT * FROM users ORDER BY id LIMIT $1"
        )
        .bind(limit)
        .fetch_all(pool)
        .await?
    };

    Ok(users)
}
```

## Performance Monitoring

### Collecting Pool Metrics

```rust
use iron_core::db::PoolMetrics;

// Collect current pool metrics
let metrics = PoolMetrics::collect(&pool);

println!("Active connections: {}", metrics.active_connections);
println!("Idle connections: {}", metrics.idle_connections);
println!("Pool utilization: {:.1}%", metrics.utilization * 100.0);

// Health checks
if metrics.is_under_pressure() {
    eprintln!("⚠️  Pool under pressure (>80% utilization)");
}

if !metrics.is_healthy() {
    eprintln!("⚠️  Pool unhealthy (no idle connections)");
}
```

### Tracking Query Performance

```rust
use iron_core::db::{QueryMetrics, QueryTracker};

// Create metrics tracker
let metrics = QueryMetrics::new();

// Track query execution
async fn execute_query(pool: &PgPool, metrics: QueryMetrics) -> Result<()> {
    let tracker = QueryTracker::start(metrics.clone(), 500);

    match sqlx::query("SELECT * FROM users").fetch_all(pool).await {
        Ok(_) => tracker.finish(),  // Record success
        Err(e) => {
            tracker.fail();  // Record failure
            return Err(e.into());
        }
    }

    Ok(())
}

// View metrics
println!("{}", metrics.summary());
// Output: "Queries: 1000 total, 50 slow (5.00%), 5 failed (99.50% success), avg time: 125.50ms"
```

### Monitoring Configuration

```rust
use iron_core::db::MonitoringConfig;

// Development: verbose logging
let dev_monitoring = MonitoringConfig::development();

// Production: critical issues only
let prod_monitoring = MonitoringConfig::production();

// Disable monitoring
let no_monitoring = MonitoringConfig::disabled();
```

## Best Practices

### 1. Connection Pool Sizing

**Formula:** `connections = (requests_per_second * avg_query_time) * 1.2`

Example:
- 100 req/s
- 50ms avg query time
- Required: (100 * 0.05) * 1.2 = 6 connections

**Guidelines:**
- Start with environment presets
- Use `auto_tune()` for system-aware sizing
- Monitor utilization and adjust
- Never exceed database max_connections
- Leave 20-30% headroom for burst traffic

### 2. Index Strategy

```sql
-- Primary keys (automatic)
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    email TEXT NOT NULL UNIQUE
);

-- Foreign key indexes (manual)
CREATE INDEX idx_posts_user_id ON posts(user_id);
CREATE INDEX idx_comments_post_id ON comments(post_id);

-- Composite indexes for common queries
CREATE INDEX idx_posts_published
ON posts(user_id, published_at)
WHERE published = true;

-- Partial indexes for selective queries
CREATE INDEX idx_active_users
ON users(last_login)
WHERE active = true;
```

### 3. Query Optimization Checklist

- [ ] **Avoid SELECT \***: Select only needed columns
- [ ] **Use LIMIT**: Always paginate large result sets
- [ ] **Prevent N+1**: Batch load associations
- [ ] **Add Indexes**: Index foreign keys and WHERE clause columns
- [ ] **Use EXPLAIN**: Analyze query execution plans
- [ ] **Cache Results**: Cache expensive queries (Redis/in-memory)
- [ ] **Prepare Statements**: Enable prepared statement caching
- [ ] **Batch Operations**: Use batch insert/update for multiple rows

### 4. Transaction Management

```rust
use iron_core::db::Transaction;

// Short-lived transactions
let mut tx = pool.begin().await?;

sqlx::query("INSERT INTO users (username) VALUES ($1)")
    .bind("alice")
    .execute(&mut *tx)
    .await?;

tx.commit().await?;

// Avoid long-running transactions
// Bad: holds connection for 10 seconds
let mut tx = pool.begin().await?;
tokio::time::sleep(Duration::from_secs(10)).await;
tx.commit().await?;
```

### 5. Connection Timeout Tuning

```rust
// Aggressive timeouts for high-load scenarios
let config = PoolConfig::production()
    .high_concurrency();  // acquire_timeout: 15s

// Relaxed timeouts for low-traffic
let config = PoolConfig::production()
    .low_latency();  // longer lifetimes, always warm
```

## Troubleshooting

### Connection Pool Exhaustion

**Symptoms:**
- "connection pool timed out" errors
- High acquire_timeout metrics
- Request latency spikes

**Solutions:**

1. **Increase max_connections:**
```rust
let pool = PoolOptions::new(db_url, Environment::Production)
    .max_connections(100)
    .build()
    .await?;
```

2. **Reduce acquire_timeout** (fail fast):
```rust
let config = PoolConfig::production();
config.acquire_timeout_secs = 10;  // Fail after 10s
```

3. **Fix connection leaks:**
```rust
// Bad: connection not returned
let conn = pool.acquire().await?;
// ... do work ...
// conn dropped here, returned to pool

// Good: explicit scope
{
    let conn = pool.acquire().await?;
    // ... do work ...
} // conn returned immediately
```

### Slow Queries

**Identify slow queries:**

```rust
let metrics = QueryMetrics::new();

// Track all queries
// ...

// Check slow query percentage
if metrics.slow_query_percentage() > 10.0 {
    eprintln!("⚠️  {}% of queries are slow", metrics.slow_query_percentage());
}
```

**Optimize with EXPLAIN ANALYZE:**

```sql
EXPLAIN ANALYZE
SELECT * FROM posts WHERE user_id = 123;
```

Look for:
- Sequential scans (add indexes)
- High cost estimates
- Missing index usage

### Connection Timeouts

**Symptoms:**
- "connection timed out" errors
- Intermittent connectivity

**Solutions:**

1. **Check network connectivity**
2. **Increase connect_timeout:**
```rust
let config = PoolConfig::production();
config.connect_timeout_secs = 60;
```

3. **Enable connection testing:**
```rust
// Already enabled by default
config.to_pg_options().test_before_acquire(true)
```

### Memory Pressure

**Symptoms:**
- High memory usage
- OOM errors

**Solutions:**

1. **Reduce pool size:**
```rust
let pool = PoolOptions::new(db_url, Environment::Production)
    .max_connections(20)
    .build()
    .await?;
```

2. **Limit result set sizes:**
```rust
// Always use LIMIT
let users = sqlx::query_as::<_, User>(
    "SELECT * FROM users LIMIT $1"
)
.bind(1000)  // Cap at 1000
.fetch_all(&pool)
.await?;
```

3. **Stream large results:**
```rust
let mut rows = sqlx::query("SELECT * FROM large_table")
    .fetch(&pool);

while let Some(row) = rows.next().await? {
    // Process one row at a time
}
```

## Scaling Strategies

### Vertical Scaling (Single Database)

1. **Optimize pool size:**
```rust
let pool = PoolOptions::new(db_url, Environment::Production)
    .auto_tune()
    .build()
    .await?;
```

2. **Add CPU cores** → auto-tune adjusts pool
3. **Increase database resources** (RAM, CPU, storage)
4. **Upgrade to SSD** if using HDD

### Horizontal Scaling (Read Replicas)

```rust
// Primary (write)
let primary_pool = PoolOptions::new(primary_url, Environment::Production)
    .max_connections(50)
    .build()
    .await?;

// Read replica
let replica_pool = PoolOptions::new(replica_url, Environment::Production)
    .max_connections(100)  // More connections for reads
    .build()
    .await?;

// Route queries
async fn get_user(id: i32) -> Result<User> {
    // Read from replica
    sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_one(&replica_pool)
        .await
}

async fn create_user(user: NewUser) -> Result<User> {
    // Write to primary
    sqlx::query_as("INSERT INTO users (...) VALUES (...) RETURNING *")
        .fetch_one(&primary_pool)
        .await
}
```

### Partitioning and Sharding

**Table Partitioning (PostgreSQL):**

```sql
-- Partition by date
CREATE TABLE logs (
    id SERIAL,
    created_at TIMESTAMP NOT NULL,
    message TEXT
) PARTITION BY RANGE (created_at);

CREATE TABLE logs_2024_01 PARTITION OF logs
    FOR VALUES FROM ('2024-01-01') TO ('2024-02-01');

CREATE TABLE logs_2024_02 PARTITION OF logs
    FOR VALUES FROM ('2024-02-01') TO ('2024-03-01');
```

**Application-Level Sharding:**

```rust
// Shard by user_id
fn get_shard(user_id: i32, shard_count: usize) -> usize {
    (user_id as usize) % shard_count
}

let shards = vec![
    PoolOptions::new(shard_0_url, Environment::Production).build().await?,
    PoolOptions::new(shard_1_url, Environment::Production).build().await?,
    PoolOptions::new(shard_2_url, Environment::Production).build().await?,
];

let shard_id = get_shard(user_id, shards.len());
let pool = &shards[shard_id];

// Query specific shard
let user = sqlx::query_as("SELECT * FROM users WHERE id = $1")
    .bind(user_id)
    .fetch_one(pool)
    .await?;
```

### Caching Layer

```rust
use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;

type Cache<K, V> = Arc<RwLock<HashMap<K, V>>>;

async fn get_user_cached(
    user_id: i32,
    cache: &Cache<i32, User>,
    pool: &PgPool
) -> Result<User> {
    // Check cache
    {
        let cache_read = cache.read().await;
        if let Some(user) = cache_read.get(&user_id) {
            return Ok(user.clone());
        }
    }

    // Cache miss: query database
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    // Update cache
    {
        let mut cache_write = cache.write().await;
        cache_write.insert(user_id, user.clone());
    }

    Ok(user)
}
```

## Quick Reference

### Environment Selection Matrix

| Use Case | Environment | Config Tuning |
|----------|-------------|---------------|
| Local development | Development | None |
| CI/CD testing | Testing | None |
| Production API (<1000 req/s) | Production | `.auto_tune()` |
| High-traffic API (>1000 req/s) | Production | `.auto_tune().high_concurrency()` |
| Low-latency service | Production | `.auto_tune().low_latency()` |

### Performance Targets

| Metric | Target | Action if Exceeded |
|--------|--------|-------------------|
| Pool utilization | <80% | Increase max_connections |
| Slow query % | <5% | Add indexes, optimize queries |
| Avg query time | <100ms | Add indexes, review query plans |
| Failed queries | <0.1% | Check connection stability |
| Connection acquire time | <10ms | Increase pool size or reduce load |

### Common Optimizations Impact

| Optimization | Latency Impact | Throughput Impact |
|--------------|----------------|-------------------|
| Add index | -50% to -90% | +2x to +10x |
| Prepared statements | -10% to -20% | +10% to +30% |
| Batch loading (N+1 fix) | -80% to -95% | +5x to +20x |
| Connection pool tuning | -20% to -40% | +20% to +100% |
| Cursor pagination | -60% to -90% | +3x to +10x (large offsets) |

---

**Last Updated:** 2025-11-21
**Iron Version:** 0.1.0
**SQLx Version:** 0.7
