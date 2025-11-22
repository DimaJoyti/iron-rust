# Iron Database Module

SQLx-based database integration for the Iron web framework with compile-time verified queries, connection pooling, and repository patterns.

## Features

- **Compile-time Query Verification**: SQLx ensures queries are valid at compile time
- **Connection Pooling**: Configurable PostgreSQL connection pool with health checks
- **Repository Pattern**: Generic trait for type-safe CRUD operations
- **Error Handling**: Comprehensive error types with Axum integration
- **Transaction Support**: Built-in transaction management
- **Pagination**: Helper utilities for paginated queries

## Quick Start

### 1. Configuration

Set environment variables:

```bash
DATABASE_URL=postgres://user:pass@localhost:5432/dbname
DB_MAX_CONNECTIONS=100
DB_MIN_CONNECTIONS=10
```

### 2. Create Database Pool

```rust
use iron_core::db::{DbConfig, create_pool};

let config = DbConfig::from_env()?;
let pool = create_pool(&config).await?;
```

### 3. Define Entity and Repository

```rust
use iron_core::db::{Repository, Pool};
use sqlx::FromRow;

#[derive(FromRow)]
struct User {
    id: i64,
    email: String,
    name: String,
}

struct UserRepository {
    pool: Pool,
}

#[async_trait::async_trait]
impl Repository for UserRepository {
    type Entity = User;
    type Id = i64;

    fn pool(&self) -> &Pool {
        &self.pool
    }

    fn table_name(&self) -> &str {
        "users"
    }
}
```

### 4. Use in Route Handlers

```rust
use axum::{extract::State, Json};

async fn get_user(
    State(db): State<Pool>,
    Path(id): Path<i64>,
) -> Result<Json<User>, DbError> {
    let repo = UserRepository::new(db);
    let user = repo.find_by_id(id).await?;
    Ok(Json(user))
}
```

## Module Structure

```
db/
├── mod.rs           - Public exports
├── config.rs        - Database configuration
├── pool.rs          - Connection pool management
├── error.rs         - Error types and conversions
├── repository.rs    - Repository pattern trait
└── README.md        - This file
```

## Configuration Options

| Variable | Default | Description |
|----------|---------|-------------|
| DATABASE_URL | Required | PostgreSQL connection string |
| DB_MAX_CONNECTIONS | 100 | Maximum pool size |
| DB_MIN_CONNECTIONS | 10 | Minimum idle connections |
| DB_CONNECT_TIMEOUT | 30 | Connection timeout (seconds) |
| DB_IDLE_TIMEOUT | 600 | Idle connection timeout |
| DB_MAX_LIFETIME | 1800 | Maximum connection lifetime |
| DB_LOG_STATEMENTS | debug | Enable query logging |

## Error Types

The `DbError` enum provides comprehensive error handling:

- `NotFound` - Resource not found (404)
- `Conflict` - Unique constraint violation (409)
- `Connection` - Database connection error (503)
- `Query` - Query execution error (500)
- `Migration` - Migration error (500)
- `Transaction` - Transaction error (500)
- `Configuration` - Invalid configuration (500)
- `Pool` - Connection pool error (503)

All errors implement `IntoResponse` for seamless Axum integration.

## Repository Pattern

The `Repository` trait provides default implementations for common operations:

```rust
// Find by ID
let user = repo.find_by_id(1).await?;

// Find all
let users = repo.find_all().await?;

// Paginated query
let users = repo.find_paginated(limit, offset).await?;

// Count
let total = repo.count().await?;

// Delete
let deleted = repo.delete_by_id(1).await?;

// Check existence
let exists = repo.exists(1).await?;

// Transaction
let mut tx = repo.begin_transaction().await?;
```

## Custom Queries

For queries beyond the repository trait:

```rust
impl UserRepository {
    async fn find_by_email(&self, email: &str) -> DbResult<User> {
        sqlx::query_as!(
            User,
            "SELECT * FROM users WHERE email = $1",
            email
        )
        .fetch_optional(self.pool())
        .await?
        .ok_or(DbError::NotFound)
    }

    async fn activate(&self, id: i64) -> DbResult<User> {
        sqlx::query_as!(
            User,
            "UPDATE users SET active = true WHERE id = $1 RETURNING *",
            id
        )
        .fetch_one(self.pool())
        .await
        .map_err(Into::into)
    }
}
```

## Pagination

Built-in pagination helpers:

```rust
use iron_core::db::{Pagination, PaginatedResponse};

let pagination = Pagination::new(page, per_page);
let data = repo.find_paginated(pagination.limit(), pagination.offset()).await?;
let total = repo.count().await?;

let response = PaginatedResponse::new(data, pagination, total);
// response.has_next(), response.has_prev(), etc.
```

## Transactions

Safe transaction handling:

```rust
let mut tx = repo.begin_transaction().await?;

sqlx::query!("INSERT INTO users (email) VALUES ($1)", "user@example.com")
    .execute(&mut *tx)
    .await?;

tx.commit().await?;
```

## Health Checks

Monitor database health:

```rust
use iron_core::db::{health_check, PoolStats};

// Simple health check
health_check(&pool).await?;

// Detailed pool statistics
let stats = PoolStats::from_pool(&pool);
println!("Pool utilization: {}%", stats.utilization());
```

## Examples

See `/examples/db_integration.rs` for a complete working example with Axum integration.

## Testing

Unit tests are included for configuration, pagination, and error handling:

```bash
cargo test -p iron-core --lib db
```
