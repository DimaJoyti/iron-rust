# Database Optimization Quick Start

Get started with optimized database connections in 5 minutes.

## Step 1: Add to Your Project

Database support is built into `iron-core`:

```toml
[dependencies]
iron-core = { version = "0.1", features = ["db"] }
sqlx = { version = "0.7", features = ["postgres", "runtime-tokio"] }
```

## Step 2: Set Up Connection Pool

### Option A: Production-Ready Defaults (Recommended)

```rust
use iron_core::db::{PoolOptions, Environment};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let database_url = std::env::var("DATABASE_URL")?;

    // Production-ready pool with auto-tuning
    let pool = PoolOptions::new(database_url, Environment::Production)
        .auto_tune()  // Automatically size based on CPU cores
        .build()
        .await?;

    // Use the pool
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await?;

    println!("Total users: {}", row.0);

    Ok(())
}
```

### Option B: Custom Configuration

```rust
use iron_core::db::PoolConfig;

let pool = PoolOptions::with_config(
    database_url,
    PoolConfig::production()
        .auto_tune_for_system()
        .high_concurrency()  // For high-traffic apps
)
.build()
.await?;
```

## Step 3: Run Optimized Queries

### Prevent N+1 Queries

```rust
use iron_core::db::QueryBuilder;

let query_builder = QueryBuilder::new(pool);

// Load multiple records efficiently
let user_ids = vec![1, 2, 3, 4, 5];
let users: Vec<User> = query_builder
    .load_by_ids("users", "id", &user_ids, "id, username, email")
    .await?;
```

### Batch Insert

```rust
let new_users = vec![
    ("alice", "alice@example.com"),
    ("bob", "bob@example.com"),
];

query_builder.batch_insert(
    "users",
    &["username", "email"],
    100,  // batch size
    |query, (username, email)| {
        query.bind(username).bind(email)
    },
    new_users
).await?;
```

## Step 4: Monitor Performance

```rust
use iron_core::db::{QueryMetrics, QueryTracker, PoolMetrics};

// Track query performance
let metrics = QueryMetrics::new();

let tracker = QueryTracker::start(metrics.clone(), 500);
let result = sqlx::query("SELECT * FROM users").fetch_all(&pool).await;
match result {
    Ok(_) => tracker.finish(),
    Err(_) => tracker.fail(),
}

// View metrics
println!("{}", metrics.summary());

// Check pool health
let pool_metrics = PoolMetrics::collect(&pool);
if pool_metrics.is_under_pressure() {
    eprintln!("⚠️  Pool utilization: {:.1}%", pool_metrics.utilization * 100.0);
}
```

## Configuration Presets

### Development

```rust
Environment::Development
// - Max 10 connections
// - Verbose query logging (>100ms)
// - Relaxed timeouts
```

### Production

```rust
Environment::Production
// - Max 50 connections (auto-tuned)
// - Critical logging only (>500ms)
// - Optimized timeouts
```

### Testing

```rust
Environment::Testing
// - Max 5 connections
// - Minimal logging
// - Fast teardown
```

## Common Patterns

### Read/Write Pool Split

```rust
// Write pool (primary)
let write_pool = PoolOptions::new(primary_url, Environment::Production)
    .max_connections(50)
    .build()
    .await?;

// Read pool (replica)
let read_pool = PoolOptions::new(replica_url, Environment::Production)
    .max_connections(100)  // More connections for reads
    .build()
    .await?;
```

### High Concurrency

```rust
let pool = PoolOptions::new(db_url, Environment::Production)
    .auto_tune()
    .high_concurrency()
    .build()
    .await?;
```

### Low Latency

```rust
let pool = PoolOptions::new(db_url, Environment::Production)
    .auto_tune()
    .low_latency()
    .build()
    .await?;
```

## Environment Variables

Create a `.env` file:

```bash
DATABASE_URL=postgresql://user:password@localhost:5432/dbname
```

Load in your application:

```rust
dotenvy::dotenv().ok();
let database_url = std::env::var("DATABASE_URL")?;
```

## Next Steps

- Read [Full Optimization Guide](./DATABASE_OPTIMIZATION.md)
- Run the [example](../examples/database_optimization.rs): `cargo run --example database_optimization`
- Review query patterns and anti-patterns
- Set up monitoring dashboards

## Troubleshooting

### "Connection pool timed out"

Increase max connections:

```rust
.max_connections(100)
```

### Slow queries

Enable logging and check execution plans:

```rust
Environment::Development  // Logs queries >100ms
```

### High memory usage

Reduce pool size:

```rust
.max_connections(20)
```

## Performance Checklist

- [ ] Use `.auto_tune()` for system-aware sizing
- [ ] Enable prepared statement caching (default in production)
- [ ] Prevent N+1 queries with batch loading
- [ ] Add indexes for foreign keys and WHERE clauses
- [ ] Use `LIMIT` for large result sets
- [ ] Monitor pool utilization (<80%)
- [ ] Track slow queries (<5%)

## Resources

- [SQLx Documentation](https://docs.rs/sqlx)
- [PostgreSQL Performance Tips](https://wiki.postgresql.org/wiki/Performance_Optimization)
- [Connection Pool Sizing](https://github.com/brettwooldridge/HikariCP/wiki/About-Pool-Sizing)
