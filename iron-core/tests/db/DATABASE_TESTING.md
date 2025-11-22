# Database Testing Architecture

Comprehensive database testing infrastructure for Iron framework.

## Architecture Overview

### Test Infrastructure Layers

```
┌─────────────────────────────────────────┐
│         Application Layer                │
│  (iron-core database module)            │
└─────────────────┬───────────────────────┘
                  │
┌─────────────────▼───────────────────────┐
│         Test Layer                       │
│  ├── Test Utilities (TestDb, helpers)   │
│  ├── Test Models (TestUser, TestPost)   │
│  └── Fixtures (seed data, schemas)      │
└─────────────────┬───────────────────────┘
                  │
┌─────────────────▼───────────────────────┐
│    Transaction Isolation Layer          │
│  (Automatic rollback per test)          │
└─────────────────┬───────────────────────┘
                  │
┌─────────────────▼───────────────────────┐
│     Connection Pool Layer                │
│  (Reusable pool across tests)           │
└─────────────────┬───────────────────────┘
                  │
┌─────────────────▼───────────────────────┐
│    PostgreSQL Test Database             │
│  (Docker container)                      │
└─────────────────────────────────────────┘
```

## Transaction-Based Isolation

### Why Transaction Isolation?

1. **Fast**: No database cleanup between tests
2. **Safe**: Tests cannot affect each other
3. **Concurrent**: Multiple tests can run in parallel
4. **Simple**: Automatic rollback on test completion

### How It Works

```rust
pub struct TestDb {
    tx: Option<Transaction<'static, Postgres>>,
}

impl Drop for TestDb {
    fn drop(&mut self) {
        // Automatic rollback when test ends
        tokio::spawn(async move {
            tx.rollback().await
        });
    }
}
```

### Test Execution Flow

```
1. Test starts
   ├─> Create transaction
   ├─> Execute test operations
   ├─> Make assertions
   └─> Drop TestDb
       └─> Auto-rollback (cleanup)

2. Next test starts (fresh state)
```

## Test Categories

### 1. Configuration Tests (`config_tests.rs`)

Tests database configuration and validation:

- Default values
- Environment variable parsing
- URL validation
- Serialization/deserialization
- Connection timeout settings

**Coverage**: 10+ tests

### 2. Connection Tests (`connection_tests.rs`)

Tests connection pool behavior:

- Health checks
- Connection acquisition/release
- Prepared statement execution
- Query timeouts
- Connection reuse
- Error handling

**Coverage**: 12+ tests

### 3. Pool Tests (`pool_tests.rs`)

Tests pool management and tuning:

- Pool creation (dev/prod/test envs)
- Concurrent connection handling
- Connection limits
- Auto-tuning algorithms
- High-concurrency optimization
- Low-latency configuration
- Pool size recommendations

**Coverage**: 15+ tests

### 4. CRUD Tests (`crud_tests.rs`)

Tests basic database operations:

- Insert (single, multiple, bulk)
- Read (by ID, all, paginated)
- Update (single field, multiple fields)
- Delete (single, cascade)
- Constraint violations (unique, foreign key)
- Filtering and searching
- Pagination

**Coverage**: 18+ tests

### 5. Transaction Tests (`transaction_tests.rs`)

Tests transaction behavior:

- Commit and rollback
- Transaction isolation
- Error rollback
- Multiple operations
- Savepoints
- Concurrent transactions
- Timeout handling
- Complex joins in transactions

**Coverage**: 14+ tests

### 6. Query Tests (`query_tests.rs`)

Tests complex SQL queries:

- JOINs (INNER, LEFT, FULL)
- Aggregations (COUNT, SUM, GROUP BY)
- HAVING clauses
- Subqueries
- ORDER BY multiple columns
- LIMIT/OFFSET pagination
- WHERE IN clauses
- LIKE pattern matching
- CASE expressions
- DISTINCT values
- Full-text search (ILIKE)
- BETWEEN clauses
- COALESCE functions

**Coverage**: 16+ tests

## Test Utilities API

### TestDb

Main test database wrapper:

```rust
// Create new test with transaction
let mut db = TestDb::new().await;

// Clean all tables
db.clean().await?;

// Load seed data (alice, bob, charlie)
db.seed().await?;

// Get transaction reference
let tx = db.tx();

// Execute SQL
db.execute("INSERT INTO ...").await?;

// Commit (optional, usually rely on drop)
db.commit().await?;
```

### Helper Functions

```rust
// Insert test data
insert_user(tx, "alice", "alice@example.com").await?;
insert_post(tx, user_id, "Title", "Content", published).await?;

// Query helpers
count_rows(tx, "users").await?;
user_exists(tx, "alice").await?;
```

### Test Models

```rust
#[derive(sqlx::FromRow)]
pub struct TestUser {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub is_active: bool,
}

#[derive(sqlx::FromRow)]
pub struct TestPost {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub content: String,
    pub published: bool,
}
```

## Performance Characteristics

### Connection Pool Reuse

- **Single pool** shared across all tests
- **Lazy initialization** on first test
- **Connection reuse** within transaction boundaries
- **No overhead** from repeated pool creation

### Transaction Overhead

```
Traditional cleanup:  TRUNCATE + INSERT = ~50ms per test
Transaction-based:    BEGIN + ROLLBACK = ~2ms per test

Speedup: 25x faster
```

### Parallel Execution

Tests can run in parallel because:
1. Each test has isolated transaction
2. No shared state outside transactions
3. Connection pool handles concurrency

```bash
# Sequential (slow)
cargo test --test db_integration -- --test-threads=1

# Parallel (fast, but may have race conditions)
cargo test --test db_integration
```

## CI/CD Integration

### GitHub Actions Workflow

```yaml
services:
  postgres:
    image: postgres:16-alpine
    env:
      POSTGRES_DB: iron_test
      POSTGRES_USER: test
      POSTGRES_PASSWORD: test
```

### Test Stages

1. **Setup**: Start PostgreSQL service
2. **Migrations**: Run SQLx migrations
3. **Fixtures**: Load test schemas and seed data
4. **Tests**: Execute integration tests
5. **Cleanup**: Automatic (service container stops)

### Optimization Strategies

- **Caching**: Cargo dependencies cached
- **Parallel jobs**: Linting runs separately
- **Conditional**: Only runs on DB code changes
- **Fail-fast**: Stops on first failure

## Test Data Management

### Fixtures

```
fixtures/
├── 01_init.sql    # Schema (users, posts, comments, tags)
└── 02_seed.sql    # Sample data (3 users, 5 posts, 5 comments)
```

### Seed Data

Standard test data available via `db.seed()`:

- **Users**: alice, bob, charlie
- **Posts**: Various published/draft posts
- **Tags**: rust, web, database, testing
- **Comments**: Sample comments on posts

### Custom Test Data

```rust
#[tokio::test]
async fn test_custom_data() {
    let mut db = TestDb::new().await;
    db.clean().await?;

    // Insert custom test data
    for i in 1..=100 {
        insert_user(
            db.tx(),
            &format!("user{}", i),
            &format!("user{}@example.com", i)
        ).await?;
    }

    // Test with custom data
}
```

## Error Handling Patterns

### Testing Constraint Violations

```rust
#[tokio::test]
async fn test_unique_violation() {
    let mut db = TestDb::new().await;
    db.clean().await?;

    insert_user(db.tx(), "alice", "alice@example.com").await?;

    // Should fail
    let result = insert_user(db.tx(), "alice", "different@example.com").await;
    assert!(result.is_err());

    // Check error type
    match result {
        Err(sqlx::Error::Database(e)) => {
            assert_eq!(e.code(), Some("23505")); // unique_violation
        }
        _ => panic!("Expected database error"),
    }
}
```

### Testing Rollback on Error

```rust
#[tokio::test]
async fn test_rollback_on_error() {
    let pool = get_test_pool().await;
    let mut tx = pool.begin().await?;

    insert_user(&mut tx, "alice", "alice@example.com").await?;

    // Cause error
    let _ = insert_user(&mut tx, "alice", "duplicate@example.com").await;

    // Rollback
    tx.rollback().await?;

    // Verify nothing persisted
    let mut db = TestDb::new().await;
    let count = count_rows(db.tx(), "users").await?;
    assert_eq!(count, 0);
}
```

## Best Practices

### 1. Test Naming

```rust
// Good
#[tokio::test]
async fn test_insert_user_with_unique_email_succeeds() { }

// Bad
#[tokio::test]
async fn test1() { }
```

### 2. Arrange-Act-Assert

```rust
#[tokio::test]
async fn test_example() {
    // Arrange
    let mut db = TestDb::new().await;
    db.clean().await?;

    // Act
    let result = insert_user(db.tx(), "alice", "alice@example.com").await;

    // Assert
    assert!(result.is_ok());
}
```

### 3. Test Independence

```rust
// Good: Each test creates own state
#[tokio::test]
async fn test_a() {
    let mut db = TestDb::new().await;
    db.seed().await?;
    // ...
}

#[tokio::test]
async fn test_b() {
    let mut db = TestDb::new().await;
    db.seed().await?;
    // ...
}
```

### 4. Descriptive Assertions

```rust
// Good
assert_eq!(
    user.email,
    "alice@example.com",
    "User email should match inserted value"
);

// Bad
assert_eq!(user.email, "alice@example.com");
```

### 5. Test Error Cases

```rust
// Test both success and failure
#[tokio::test]
async fn test_insert_succeeds() { }

#[tokio::test]
async fn test_insert_duplicate_fails() { }
```

## Troubleshooting Guide

### Issue: Tests Hang

**Cause**: Deadlock or slow query

**Solution**:
```bash
# Add timeout
RUST_LOG=sqlx=debug cargo test --test db_integration -- --test-threads=1

# Check for long-running queries
PGPASSWORD=test psql -h localhost -p 5433 -U test -d iron_test \
  -c "SELECT * FROM pg_stat_activity WHERE state = 'active'"
```

### Issue: Port Conflict

**Cause**: Port 5433 already in use

**Solution**:
```yaml
# docker-compose.test.yml
ports:
  - "5434:5432"

# .env.test
DATABASE_URL=postgres://test:test@localhost:5434/iron_test
```

### Issue: Schema Mismatch

**Cause**: Migrations out of sync

**Solution**:
```bash
# Reset database
docker-compose -f docker-compose.test.yml down -v
docker-compose -f docker-compose.test.yml up -d
sleep 5

# Run migrations
cd iron-core
sqlx migrate run --database-url postgres://test:test@localhost:5433/iron_test
```

## Future Enhancements

### Planned Features

1. **Property-based testing**: Use `proptest` for fuzzing
2. **Performance benchmarks**: Criterion.rs integration
3. **Migration testing**: Up/down migration validation
4. **Snapshot testing**: Schema snapshot comparisons
5. **Load testing**: Concurrent connection stress tests

### Potential Optimizations

1. **Test parallelization**: Smarter dependency analysis
2. **Fixture caching**: Reuse fixture transactions
3. **Query optimization**: Analyze slow test queries
4. **Connection pool tuning**: Environment-specific configs
