//! Database test utilities and helpers

use iron_core::db::{create_pool, DbConfig, Pool};
use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Global test database pool for reuse across tests
static TEST_POOL: Mutex<Option<Arc<Pool>>> = Mutex::const_new(None);

/// Get or create test database pool
pub async fn get_test_pool() -> Pool {
    let mut pool_guard = TEST_POOL.lock().await;

    if let Some(pool) = pool_guard.as_ref() {
        return pool.as_ref().clone();
    }

    let config = DbConfig {
        url: std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://localhost/iron_test".to_string()),
        max_connections: 5,
        min_connections: 1,
        connect_timeout: 10,
        idle_timeout: 30,
        max_lifetime: 300,
        log_statements: true,
    };
    let pool = create_pool(&config)
        .await
        .expect("Failed to create test database pool");

    *pool_guard = Some(Arc::new(pool.clone()));

    pool
}

/// Setup test database with fresh transaction
pub async fn setup_test_db() -> TestDb {
    let pool = get_test_pool().await;
    let tx = pool.begin().await.expect("Failed to begin transaction");

    TestDb {
        pool: pool.clone(),
        tx: Some(tx),
    }
}

/// Test database wrapper with automatic rollback
pub struct TestDb {
    pool: Pool,
    tx: Option<sqlx::Transaction<'static, sqlx::Postgres>>,
}

impl TestDb {
    /// Get reference to pool
    pub fn pool(&self) -> &Pool {
        &self.pool
    }

    /// Get mutable reference to transaction
    pub fn tx_mut(&mut self) -> &mut sqlx::Transaction<'static, sqlx::Postgres> {
        self.tx.as_mut().expect("Transaction already consumed")
    }

    /// Execute SQL within transaction
    pub async fn execute(&mut self, sql: &str) -> Result<(), sqlx::Error> {
        sqlx::query(sql).execute(&mut **self.tx.as_mut().unwrap()).await?;
        Ok(())
    }

    /// Clean all tables for fresh test state
    pub async fn clean(&mut self) -> Result<(), sqlx::Error> {
        sqlx::query("TRUNCATE users, posts, comments, tags, post_tags RESTART IDENTITY CASCADE")
            .execute(&mut **self.tx.as_mut().unwrap())
            .await?;
        Ok(())
    }

    /// Seed test data
    pub async fn seed(&mut self) -> Result<(), sqlx::Error> {
        self.clean().await?;

        // Insert test users
        sqlx::query(
            "INSERT INTO users (username, email, password_hash) VALUES
             ('alice', 'alice@example.com', '$2b$12$hash1'),
             ('bob', 'bob@example.com', '$2b$12$hash2')"
        )
        .execute(&mut **self.tx.as_mut().unwrap())
        .await?;

        Ok(())
    }
}

impl Drop for TestDb {
    fn drop(&mut self) {
        if let Some(tx) = self.tx.take() {
            // Transaction will automatically rollback when dropped
            tokio::spawn(async move {
                let _ = tx.rollback().await;
            });
        }
    }
}

/// Create test user struct
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TestUser {
    pub id: i64,
    pub username: String,
    pub email: String,
}

/// Create test post struct
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TestPost {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub content: String,
    pub published: bool,
}

/// Insert test user and return ID
pub async fn insert_test_user(
    pool: &PgPool,
    username: &str,
    email: &str,
) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO users (username, email, password_hash)
         VALUES ($1, $2, '$2b$12$test')
         RETURNING id"
    )
    .bind(username)
    .bind(email)
    .fetch_one(pool)
    .await?;

    Ok(row.0)
}

/// Insert test post and return ID
pub async fn insert_test_post(
    pool: &PgPool,
    user_id: i64,
    title: &str,
    content: &str,
    published: bool,
) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO posts (user_id, title, content, published)
         VALUES ($1, $2, $3, $4)
         RETURNING id"
    )
    .bind(user_id)
    .bind(title)
    .bind(content)
    .bind(published)
    .fetch_one(pool)
    .await?;

    Ok(row.0)
}

/// Count rows in table
pub async fn count_rows(pool: &PgPool, table: &str) -> Result<i64, sqlx::Error> {
    let query = format!("SELECT COUNT(*) FROM {}", table);
    let row: (i64,) = sqlx::query_as(&query).fetch_one(pool).await?;
    Ok(row.0)
}

/// Assert table has expected row count
#[macro_export]
macro_rules! assert_row_count {
    ($pool:expr, $table:expr, $expected:expr) => {
        let count = count_rows($pool, $table).await.unwrap();
        assert_eq!(count, $expected, "Expected {} rows in {}, found {}", $expected, $table, count);
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_pool_creation() {
        let pool = get_test_pool().await;
        assert!(pool.acquire().await.is_ok());
    }

    #[tokio::test]
    async fn test_transaction_setup() {
        let db = setup_test_db().await;
        assert!(db.tx.is_some());
    }

    #[tokio::test]
    async fn test_clean_database() {
        let mut db = setup_test_db().await;
        db.clean().await.expect("Failed to clean database");

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&mut **db.tx.as_mut().unwrap())
            .await
            .unwrap();

        assert_eq!(count, 0);
    }

    #[tokio::test]
    async fn test_seed_database() {
        let mut db = setup_test_db().await;
        db.seed().await.expect("Failed to seed database");

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&mut **db.tx.as_mut().unwrap())
            .await
            .unwrap();

        assert_eq!(count, 2);
    }

    #[tokio::test]
    async fn test_insert_user() {
        let pool = get_test_pool().await;

        let user_id = insert_test_user(
            &pool,
            "testuser",
            "test@example.com"
        ).await.unwrap();

        assert!(user_id > 0);
    }
}
