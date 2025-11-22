# Database Integration Quick Reference

## Setup

```bash
export DATABASE_URL=postgres://user:pass@localhost:5432/db
export DB_MAX_CONNECTIONS=100
```

## Basic Usage

### Create Pool
```rust
use iron_core::db::{DbConfig, create_pool};

let config = DbConfig::from_env()?;
let pool = create_pool(&config).await?;
```

### Define Entity
```rust
use sqlx::FromRow;

#[derive(FromRow)]
struct User {
    id: i64,
    email: String,
}
```

### Implement Repository
```rust
use iron_core::db::{Repository, Pool};

struct UserRepository {
    pool: Pool,
}

#[async_trait::async_trait]
impl Repository for UserRepository {
    type Entity = User;
    type Id = i64;

    fn pool(&self) -> &Pool { &self.pool }
    fn table_name(&self) -> &str { "users" }
}
```

### Use in Routes
```rust
use axum::{extract::State, Json};
use iron_core::db::{DbError, Pool};

async fn get_user(
    State(db): State<Pool>,
    Path(id): Path<i64>,
) -> Result<Json<User>, DbError> {
    let repo = UserRepository::new(db);
    let user = repo.find_by_id(id).await?;
    Ok(Json(user))
}
```

## Common Operations

### CRUD
```rust
// Create
let user = sqlx::query_as::<_, User>("INSERT INTO users (email) VALUES ($1) RETURNING *")
    .bind("user@example.com")
    .fetch_one(&pool)
    .await?;

// Read
let user = repo.find_by_id(1).await?;
let users = repo.find_all().await?;

// Update
let user = sqlx::query_as::<_, User>("UPDATE users SET email = $2 WHERE id = $1 RETURNING *")
    .bind(id)
    .bind("new@example.com")
    .fetch_one(&pool)
    .await?;

// Delete
let deleted = repo.delete_by_id(1).await?;
```

### Pagination
```rust
use iron_core::db::{Pagination, PaginatedResponse};

let page = Pagination::new(page_num, per_page);
let data = repo.find_paginated(page.limit(), page.offset()).await?;
let total = repo.count().await?;
let response = PaginatedResponse::new(data, page, total);
```

### Transactions
```rust
let mut tx = repo.begin_transaction().await?;

sqlx::query("INSERT INTO users (email) VALUES ($1)")
    .bind("user@example.com")
    .execute(&mut *tx)
    .await?;

tx.commit().await?;
```

### Health Check
```rust
use iron_core::db::health_check;

health_check(&pool).await?;
```

## Error Handling

All DbError variants automatically convert to HTTP responses:

```rust
async fn handler() -> Result<Json<Data>, DbError> {
    // DbError::NotFound -> 404
    // DbError::Conflict -> 409
    // DbError::Connection -> 503
    Ok(Json(data))
}
```

## Monitoring

```rust
use iron_core::db::PoolStats;

let stats = PoolStats::from_pool(&pool);
println!("Pool utilization: {}%", stats.utilization());
assert!(stats.is_healthy());
```

## Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| DATABASE_URL | Required | Connection string |
| DB_MAX_CONNECTIONS | 100 | Max pool size |
| DB_MIN_CONNECTIONS | 10 | Min idle |
| DB_CONNECT_TIMEOUT | 30 | Timeout (sec) |
| DB_IDLE_TIMEOUT | 600 | Idle timeout |
| DB_MAX_LIFETIME | 1800 | Max lifetime |

## Testing

```bash
# Run db tests
cargo test -p iron-core --lib db

# Check example
cargo check --example db_integration

# Run example (needs Postgres)
cargo run --example db_integration
```
