//! Transaction management utilities

use sqlx::{PgPool, Postgres};

use super::error::{DatabaseError, Result};

/// Transaction wrapper for easier handling
pub struct Transaction<'a> {
    tx: sqlx::Transaction<'a, Postgres>,
}

impl<'a> Transaction<'a> {
    /// Create new transaction wrapper
    pub fn new(tx: sqlx::Transaction<'a, Postgres>) -> Self {
        Self { tx }
    }

    /// Get mutable reference to underlying transaction
    pub fn as_mut(&mut self) -> &mut sqlx::Transaction<'a, Postgres> {
        &mut self.tx
    }

    /// Commit transaction
    pub async fn commit(self) -> Result<()> {
        self.tx
            .commit()
            .await
            .map_err(|e| DatabaseError::Transaction(e.to_string()))
    }

    /// Rollback transaction
    pub async fn rollback(self) -> Result<()> {
        self.tx
            .rollback()
            .await
            .map_err(|e| DatabaseError::Transaction(e.to_string()))
    }
}

/// Begin a transaction on the pool
pub async fn begin_transaction(pool: &PgPool) -> Result<Transaction<'_>> {
    let tx = pool
        .begin()
        .await
        .map_err(|e| DatabaseError::Transaction(e.to_string()))?;

    Ok(Transaction::new(tx))
}

/// Execute operations within a transaction
pub async fn with_transaction<F, T>(pool: &PgPool, f: F) -> Result<T>
where
    F: FnOnce(&mut sqlx::Transaction<'_, Postgres>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T>> + Send + '_>>,
{
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| DatabaseError::Transaction(e.to_string()))?;

    match f(&mut tx).await {
        Ok(result) => {
            tx.commit()
                .await
                .map_err(|e| DatabaseError::Transaction(e.to_string()))?;
            Ok(result)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}
