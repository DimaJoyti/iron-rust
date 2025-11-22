# Database Testing Guide

Comprehensive guide for Iron framework database testing infrastructure.

## Table of Contents

- [Quick Start](#quick-start)
- [Test Structure](#test-structure)
- [Running Tests](#running-tests)
- [Writing Tests](#writing-tests)
- [Test Utilities](#test-utilities)
- [Troubleshooting](#troubleshooting)
- [CI/CD Integration](#cicd-integration)

## Quick Start

### Prerequisites

- Docker and Docker Compose
- Rust 1.70+
- PostgreSQL client tools (optional)

### Start Test Database

```bash
# Start PostgreSQL test database
docker-compose -f docker-compose.test.yml up -d

# Verify database is running
docker-compose -f docker-compose.test.yml ps
```

### Run Tests

```bash
# Run all database tests
cargo test --test db_integration

# Run specific test module
cargo test --test db_integration config_tests

# Run with output
cargo test --test db_integration -- --nocapture

# Run single test
cargo test --test db_integration test_insert_single_user
```

## Test Structure

```
iron-core/tests/db/
├── mod.rs                  # Test module entry point
├── test_utils.rs           # Test utilities and helpers
├── config_tests.rs         # Configuration tests
├── connection_tests.rs     # Connection pool tests
├── pool_tests.rs           # Pool management tests
├── crud_tests.rs           # CRUD operation tests
├── transaction_tests.rs    # Transaction tests
├── query_tests.rs          # Complex query tests
└── README.md              # This file

iron-core/tests/fixtures/
├── 01_init.sql            # Schema initialization
└── 02_seed.sql            # Test seed data
```

## Running Tests

### Local Development

```bash
# Set environment variables
export DATABASE_URL=postgres://test:test@localhost:5433/iron_test

# Run all tests (sequential for DB tests)
cargo test --test db_integration -- --test-threads=1

# Run with logging
RUST_LOG=debug cargo test --test db_integration -- --nocapture

# Run specific category
cargo test --test db_integration crud_tests::
cargo test --test db_integration transaction_tests::
```

### Docker-Based Tests

```bash
# Start database
docker-compose -f docker-compose.test.yml up -d

# Wait for database
until docker-compose -f docker-compose.test.yml exec test-db pg_isready; do sleep 1; done

# Run tests
cargo test --test db_integration

# Cleanup
docker-compose -f docker-compose.test.yml down -v
```

### CI/CD

Tests run automatically on GitHub Actions for:
- Push to `main` or `develop`
- Pull requests
- Changes to database code or tests

## Writing Tests

### Basic Test Pattern

```rust
use super::test_utils::*;

#[tokio::test]
async fn test_example() {
    // Setup: Get test database with transaction
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    // Execute: Perform operations
    let user_id = insert_user(db.tx(), "alice", "alice@example.com")
        .await
        .unwrap();

    // Verify: Assert expectations
    assert!(user_id > 0);

    // Cleanup: Transaction auto-rollbacks on drop
}
```

### Transaction Isolation

All tests use transaction-based isolation:

```rust
#[tokio::test]
async fn test_isolated() {
    let mut db = TestDb::new().await;
    // All changes happen in transaction
    // Automatically rolled back after test
}
```

### Test Fixtures

```rust
#[tokio::test]
async fn test_with_seed_data() {
    let mut db = TestDb::new().await;
    db.seed().await.unwrap(); // Loads standard test data

    let count = count_rows(db.tx(), "users").await.unwrap();
    assert_eq!(count, 3); // alice, bob, charlie
}
```

### Testing Errors

```rust
#[tokio::test]
async fn test_unique_constraint() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();

    // Should fail on duplicate
    let result = insert_user(db.tx(), "alice", "different@example.com").await;
    assert!(result.is_err());
}
```

### Concurrent Operations

```rust
#[tokio::test]
async fn test_concurrent() {
    let pool = get_test_pool().await;
    let mut handles = vec![];

    for i in 0..5 {
        let pool_ref = pool;
        let handle = tokio::spawn(async move {
            // Concurrent operation
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.await.unwrap();
    }
}
```

## Test Utilities

### TestDb

Transaction-based test database with automatic rollback:

```rust
let mut db = TestDb::new().await;

// Execute SQL
db.execute("INSERT INTO users ...").await?;

// Clean tables
db.clean().await?;

// Seed data
db.seed().await?;

// Get transaction
let tx = db.tx();
```

### Helper Functions

```rust
// Insert test data
let user_id = insert_user(tx, "alice", "alice@example.com").await?;
let post_id = insert_post(tx, user_id, "Title", "Content", true).await?;

// Count rows
let count = count_rows(tx, "users").await?;

// Check existence
let exists = user_exists(tx, "alice").await?;
```

### Test Models

```rust
use super::test_utils::{TestUser, TestPost};

let user: TestUser = sqlx::query_as("SELECT * FROM users WHERE id = $1")
    .bind(user_id)
    .fetch_one(tx)
    .await?;

assert_eq!(user.username, "alice");
```

## Troubleshooting

### Database Connection Fails

```bash
# Check if database is running
docker-compose -f docker-compose.test.yml ps

# Check logs
docker-compose -f docker-compose.test.yml logs test-db

# Restart database
docker-compose -f docker-compose.test.yml restart test-db
```

### Port Already in Use

```bash
# Change port in docker-compose.test.yml
ports:
  - "5434:5432"  # Use different port

# Update .env.test
DATABASE_URL=postgres://test:test@localhost:5434/iron_test
```

### Tests Hang or Timeout

```bash
# Run with timeout
cargo test --test db_integration -- --test-threads=1 --timeout 60

# Check for deadlocks
RUST_LOG=debug cargo test --test db_integration -- --nocapture
```

### Schema Out of Sync

```bash
# Drop and recreate database
docker-compose -f docker-compose.test.yml down -v
docker-compose -f docker-compose.test.yml up -d

# Wait for database
sleep 5

# Run migrations
cd iron-core
sqlx migrate run --database-url postgres://test:test@localhost:5433/iron_test
```

### Test Isolation Issues

If tests affect each other:

1. Verify using `TestDb::new()` (creates fresh transaction)
2. Run tests sequentially: `--test-threads=1`
3. Check for shared state outside transactions

## CI/CD Integration

### GitHub Actions

Automatic testing on:
- Push to main/develop
- Pull requests
- Database code changes

Workflow includes:
- PostgreSQL service container
- Migration execution
- Test fixture loading
- Parallel test execution
- Code quality checks

### Local CI Simulation

```bash
# Run full CI test suite
./scripts/ci-test-db.sh

# Or manually:
docker-compose -f docker-compose.test.yml up -d
sleep 5
cargo test --test db_integration -- --test-threads=1
cargo clippy --all-targets
cargo fmt --check
docker-compose -f docker-compose.test.yml down -v
```

## Test Coverage

Current test coverage:

- **Config Tests**: 10+ tests (validation, env vars, serialization)
- **Connection Tests**: 12+ tests (health, concurrency, pooling)
- **Pool Tests**: 15+ tests (creation, limits, tuning)
- **CRUD Tests**: 18+ tests (insert, read, update, delete, constraints)
- **Transaction Tests**: 14+ tests (commit, rollback, isolation, savepoints)
- **Query Tests**: 16+ tests (joins, aggregations, subqueries, full-text)

**Total**: 85+ database tests

## Best Practices

1. **Always use TestDb** for transaction isolation
2. **Clean or seed** at test start for predictable state
3. **Test error cases** not just happy paths
4. **Use descriptive test names** that explain what's being tested
5. **Keep tests independent** - no shared state between tests
6. **Verify rollback** - tests shouldn't affect each other
7. **Test concurrency** where relevant
8. **Document complex tests** with comments

## Performance Tips

1. **Connection pooling**: Reuse test pool across tests
2. **Batch operations**: Use multi-row inserts for fixtures
3. **Index usage**: Ensure test queries use indexes
4. **Parallel execution**: Run independent tests concurrently
5. **Cleanup efficiently**: Use TRUNCATE with CASCADE

## Migration Testing

```bash
# Test migrations up
sqlx migrate run --database-url $DATABASE_URL

# Verify schema
psql $DATABASE_URL -c "\dt"

# Check migration history
psql $DATABASE_URL -c "SELECT * FROM _sqlx_migrations"
```

## Environment Variables

```bash
# .env.test
DATABASE_URL=postgres://test:test@localhost:5433/iron_test
DATABASE_HOST=localhost
DATABASE_PORT=5433
DATABASE_NAME=iron_test
DATABASE_USER=test
DATABASE_PASSWORD=test
DATABASE_MAX_CONNECTIONS=5
DATABASE_MIN_CONNECTIONS=1
```

## Resources

- [SQLx Documentation](https://docs.rs/sqlx)
- [PostgreSQL Testing Best Practices](https://www.postgresql.org/docs/current/regress.html)
- [Rust Testing Guide](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Iron Framework Documentation](../../../README.md)
