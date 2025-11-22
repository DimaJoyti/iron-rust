//! Repository pattern for database operations

use super::{DbError, DbResult, Pool};
use async_trait::async_trait;
use sqlx::{FromRow, Postgres, QueryBuilder, Transaction};

/// Generic repository trait for CRUD operations
#[async_trait]
pub trait Repository: Send + Sync {
    type Entity: for<'r> FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin;
    type Id: Send + Sync;

    fn pool(&self) -> &Pool;
    fn table_name(&self) -> &str;
    
    fn id_column(&self) -> &str {
        "id"
    }

    async fn find_by_id(&self, id: Self::Id) -> DbResult<Self::Entity>
    where
        Self::Id: for<'q> sqlx::Encode<'q, Postgres>
            + sqlx::Type<Postgres>
            + std::fmt::Display,
    {
        let query = format!(
            "SELECT * FROM {} WHERE {} = $1",
            self.table_name(),
            self.id_column()
        );

        sqlx::query_as(&query)
            .bind(id)
            .fetch_optional(self.pool())
            .await?
            .ok_or(DbError::NotFound)
    }

    async fn find_all(&self) -> DbResult<Vec<Self::Entity>> {
        let query = format!("SELECT * FROM {}", self.table_name());

        sqlx::query_as(&query)
            .fetch_all(self.pool())
            .await
            .map_err(Into::into)
    }

    async fn find_paginated(&self, limit: i64, offset: i64) -> DbResult<Vec<Self::Entity>> {
        let query = format!("SELECT * FROM {} LIMIT $1 OFFSET $2", self.table_name());

        sqlx::query_as(&query)
            .bind(limit)
            .bind(offset)
            .fetch_all(self.pool())
            .await
            .map_err(Into::into)
    }

    async fn count(&self) -> DbResult<i64> {
        let query = format!("SELECT COUNT(*) FROM {}", self.table_name());

        let (count,): (i64,) = sqlx::query_as(&query)
            .fetch_one(self.pool())
            .await?;

        Ok(count)
    }

    async fn delete_by_id(&self, id: Self::Id) -> DbResult<bool>
    where
        Self::Id: for<'q> sqlx::Encode<'q, Postgres> + sqlx::Type<Postgres>,
    {
        let query = format!(
            "DELETE FROM {} WHERE {} = $1",
            self.table_name(),
            self.id_column()
        );

        let result = sqlx::query(&query)
            .bind(id)
            .execute(self.pool())
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn exists(&self, id: Self::Id) -> DbResult<bool>
    where
        Self::Id: for<'q> sqlx::Encode<'q, Postgres> + sqlx::Type<Postgres>,
    {
        let query = format!(
            "SELECT EXISTS(SELECT 1 FROM {} WHERE {} = $1)",
            self.table_name(),
            self.id_column()
        );

        let (exists,): (bool,) = sqlx::query_as(&query)
            .bind(id)
            .fetch_one(self.pool())
            .await?;

        Ok(exists)
    }

    async fn begin_transaction(&self) -> DbResult<Transaction<'_, Postgres>> {
        self.pool()
            .begin()
            .await
            .map_err(|e| DbError::Transaction(e.to_string()))
    }
}

/// Helper for building dynamic queries
pub fn query_builder(table: &str) -> QueryBuilder<'_, Postgres> {
    QueryBuilder::new(format!("SELECT * FROM {}", table))
}

/// Pagination helper
#[derive(Debug, Clone)]
pub struct Pagination {
    pub page: i64,
    pub per_page: i64,
}

impl Pagination {
    pub fn new(page: i64, per_page: i64) -> Self {
        Self {
            page: page.max(1),
            per_page: per_page.clamp(1, 100),
        }
    }

    pub fn limit(&self) -> i64 {
        self.per_page
    }

    pub fn offset(&self) -> i64 {
        (self.page - 1) * self.per_page
    }

    pub fn total_pages(&self, total_items: i64) -> i64 {
        (total_items + self.per_page - 1) / self.per_page
    }
}

impl Default for Pagination {
    fn default() -> Self {
        Self::new(1, 25)
    }
}

/// Paginated response wrapper
#[derive(Debug, Clone)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

impl<T> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, pagination: Pagination, total: i64) -> Self {
        Self {
            data,
            page: pagination.page,
            per_page: pagination.per_page,
            total,
            total_pages: pagination.total_pages(total),
        }
    }

    pub fn has_next(&self) -> bool {
        self.page < self.total_pages
    }

    pub fn has_prev(&self) -> bool {
        self.page > 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pagination_basic() {
        let p = Pagination::new(1, 10);
        assert_eq!(p.limit(), 10);
        assert_eq!(p.offset(), 0);
    }

    #[test]
    fn test_pagination_second_page() {
        let p = Pagination::new(2, 10);
        assert_eq!(p.limit(), 10);
        assert_eq!(p.offset(), 10);
    }

    #[test]
    fn test_pagination_clamps() {
        let p = Pagination::new(0, 200);
        assert_eq!(p.page, 1);
        assert_eq!(p.per_page, 100);
    }

    #[test]
    fn test_pagination_total_pages() {
        let p = Pagination::new(1, 10);
        assert_eq!(p.total_pages(95), 10);
        assert_eq!(p.total_pages(100), 10);
        assert_eq!(p.total_pages(101), 11);
    }

    #[test]
    fn test_paginated_response() {
        let p = Pagination::new(2, 10);
        let resp = PaginatedResponse::new(vec![1, 2, 3], p, 25);

        assert_eq!(resp.page, 2);
        assert_eq!(resp.total, 25);
        assert_eq!(resp.total_pages, 3);
        assert!(resp.has_next());
        assert!(resp.has_prev());
    }
}
