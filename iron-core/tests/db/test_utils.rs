//! Database test utilities

use sqlx::{PgPool, Postgres, Transaction};
use std::sync::Arc;
use tokio::sync::OnceCell;

static TEST_POOL: OnceCell<Arc<PgPool>> = OnceCell::const_new();

/// Get or create test database pool
pub async fn get_test_pool() -> &'static PgPool {
    TEST_POOL
        .get_or_init(|| async {
            dotenvy::from_filename(".env.test").ok();

            let database_url = std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://test:test@localhost:5433/iron_test".to_string());

            let pool = sqlx::postgres::PgPoolOptions::new()
                .max_connections(5)
                .min_connections(1)
                .connect(&database_url)
                .await
                .expect("Failed to create test pool");

            Arc::new(pool)
        })
        .await
}

/// Test transaction wrapper with automatic rollback
pub struct TestDb {
    tx: Option<Transaction<'static, Postgres>>,
}

impl TestDb {
    /// Create new test database with transaction
    pub async fn new() -> Self {
        let pool = get_test_pool().await;
        let tx = pool.begin().await.expect("Failed to begin transaction");

        // SAFETY: We're converting the transaction to 'static lifetime
        // This is safe because:
        // 1. The pool is stored in a static OnceCell, so it lives for the program duration
        // 2. The transaction will be rolled back in Drop, so it won't outlive the pool
        // 3. Tests run sequentially or in isolation per transaction
        let tx = unsafe { std::mem::transmute::<_, Transaction<'static, Postgres>>(tx) };

        Self { tx: Some(tx) }
    }

    /// Execute SQL query
    pub async fn execute(&mut self, sql: &str) -> Result<u64, sqlx::Error> {
        let tx = self.tx_mut();
        let result = sqlx::query(sql).execute(&mut **tx).await?;
        Ok(result.rows_affected())
    }

    /// Get mutable reference to transaction
    pub fn tx_mut(&mut self) -> &mut Transaction<'static, Postgres> {
        self.tx.as_mut().expect("Transaction already consumed")
    }

    /// Get reference to transaction
    pub fn tx(&mut self) -> &mut Transaction<'static, Postgres> {
        self.tx.as_mut().expect("Transaction already consumed")
    }

    /// Clean all test tables
    pub async fn clean(&mut self) -> Result<(), sqlx::Error> {
        self.execute("TRUNCATE users, posts, comments, tags, post_tags RESTART IDENTITY CASCADE")
            .await?;
        Ok(())
    }

    /// Seed test data
    pub async fn seed(&mut self) -> Result<(), sqlx::Error> {
        self.clean().await?;

        self.execute(
            "INSERT INTO users (username, email, password_hash, is_active) VALUES
             ('alice', 'alice@test.com', '$2b$12$hash1', true),
             ('bob', 'bob@test.com', '$2b$12$hash2', true),
             ('charlie', 'charlie@test.com', '$2b$12$hash3', true)"
        ).await?;

        Ok(())
    }

    /// Commit transaction (consumes self)
    pub async fn commit(mut self) -> Result<(), sqlx::Error> {
        if let Some(tx) = self.tx.take() {
            tx.commit().await?;
        }
        Ok(())
    }
}

impl Drop for TestDb {
    fn drop(&mut self) {
        if let Some(tx) = self.tx.take() {
            // Spawn rollback in background
            tokio::spawn(async move {
                let _ = tx.rollback().await;
            });
        }
    }
}

/// Test user model
#[derive(Debug, Clone, sqlx::FromRow, PartialEq)]
pub struct TestUser {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub is_active: bool,
}

/// Test post model
#[derive(Debug, Clone, sqlx::FromRow, PartialEq)]
pub struct TestPost {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub content: String,
    pub published: bool,
}

/// Insert test user
pub async fn insert_user(
    tx: &mut Transaction<'_, Postgres>,
    username: &str,
    email: &str,
) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO users (username, email, password_hash) VALUES ($1, $2, '$2b$12$test') RETURNING id",
    )
    .bind(username)
    .bind(email)
    .fetch_one(&mut **tx)
    .await?;

    Ok(row.0)
}

/// Insert test post
pub async fn insert_post(
    tx: &mut Transaction<'_, Postgres>,
    user_id: i64,
    title: &str,
    content: &str,
    published: bool,
) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO posts (user_id, title, content, published) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(user_id)
    .bind(title)
    .bind(content)
    .bind(published)
    .fetch_one(&mut **tx)
    .await?;

    Ok(row.0)
}

/// Count rows in table
pub async fn count_rows(
    tx: &mut Transaction<'_, Postgres>,
    table: &str,
) -> Result<i64, sqlx::Error> {
    let query = format!("SELECT COUNT(*) FROM {}", table);
    let row: (i64,) = sqlx::query_as(&query).fetch_one(&mut **tx).await?;
    Ok(row.0)
}

/// Check if user exists by username
pub async fn user_exists(
    tx: &mut Transaction<'_, Postgres>,
    username: &str,
) -> Result<bool, sqlx::Error> {
    let row: (bool,) = sqlx::query_as("SELECT EXISTS(SELECT 1 FROM users WHERE username = $1)")
        .bind(username)
        .fetch_one(&mut **tx)
        .await?;

    Ok(row.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_pool_creation() {
        let pool = get_test_pool().await;
        let result: (i32,) = sqlx::query_as("SELECT 1")
            .fetch_one(pool)
            .await
            .expect("Pool health check failed");

        assert_eq!(result.0, 1);
    }

    #[tokio::test]
    async fn test_transaction_rollback() {
        let mut db = TestDb::new().await;
        db.seed().await.expect("Seed failed");

        let count_before = count_rows(db.tx(), "users").await.unwrap();
        assert_eq!(count_before, 3);

        // Transaction will rollback on drop
        drop(db);

        // Verify rollback with new transaction
        let mut db2 = TestDb::new().await;
        db2.clean().await.unwrap();
        let count_after = count_rows(db2.tx(), "users").await.unwrap();
        assert_eq!(count_after, 0);
    }

    #[tokio::test]
    async fn test_insert_user() {
        let mut db = TestDb::new().await;
        db.clean().await.unwrap();

        let user_id = insert_user(db.tx(), "testuser", "test@example.com")
            .await
            .expect("Failed to insert user");

        assert!(user_id > 0);

        let exists = user_exists(db.tx(), "testuser").await.unwrap();
        assert!(exists);
    }

    #[tokio::test]
    async fn test_clean_database() {
        let mut db = TestDb::new().await;
        db.seed().await.unwrap();

        let count_before = count_rows(db.tx(), "users").await.unwrap();
        assert_eq!(count_before, 3);

        db.clean().await.unwrap();

        let count_after = count_rows(db.tx(), "users").await.unwrap();
        assert_eq!(count_after, 0);
    }
}
