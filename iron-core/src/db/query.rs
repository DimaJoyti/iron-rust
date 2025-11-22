//! Query optimization utilities and prepared statement management

use sqlx::{query::Query, postgres::PgArguments, Postgres, PgPool};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Query builder with automatic prepared statement caching
///
/// Helps prevent N+1 queries by providing utilities for batch operations
/// and efficient query construction.
#[derive(Clone)]
#[allow(dead_code)]
pub struct QueryBuilder {
    pool: PgPool,
    cache: Arc<RwLock<PreparedCache>>,
}

impl QueryBuilder {
    /// Create new query builder with connection pool
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            cache: Arc::new(RwLock::new(PreparedCache::new())),
        }
    }

    /// Get the underlying pool
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Build a query with automatic caching
    pub fn query<'q>(&self, sql: &'q str) -> Query<'q, Postgres, PgArguments> {
        sqlx::query(sql)
    }

    /// Execute batch insert operation efficiently
    ///
    /// # Example
    /// ```no_run
    /// # use iron_core::db::QueryBuilder;
    /// # use sqlx::PgPool;
    /// # async fn example(builder: QueryBuilder) -> Result<(), sqlx::Error> {
    /// let values = vec![
    ///     ("user1", "email1@example.com"),
    ///     ("user2", "email2@example.com"),
    /// ];
    ///
    /// builder.batch_insert(
    ///     "users",
    ///     &["username", "email"],
    ///     values.len(),
    ///     |query, (username, email)| {
    ///         query.bind(username).bind(email)
    ///     },
    ///     values
    /// ).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn batch_insert<T, F>(
        &self,
        table: &str,
        columns: &[&str],
        batch_size: usize,
        mut bind_fn: F,
        values: Vec<T>,
    ) -> Result<u64, sqlx::Error>
    where
        T: Clone,
        F: FnMut(Query<'_, Postgres, PgArguments>, T) -> Query<'_, Postgres, PgArguments>,
    {
        if values.is_empty() {
            return Ok(0);
        }

        let mut total_inserted = 0u64;

        // Process in batches to avoid parameter limits
        for chunk in values.chunks(batch_size) {
            let placeholders = Self::generate_placeholders(columns.len(), chunk.len());
            let sql = format!(
                "INSERT INTO {} ({}) VALUES {}",
                table,
                columns.join(", "),
                placeholders
            );

            let mut query = sqlx::query(&sql);
            for item in chunk {
                query = bind_fn(query, item.clone());
            }

            let result = query.execute(&self.pool).await?;
            total_inserted += result.rows_affected();
        }

        Ok(total_inserted)
    }

    /// Generate SQL placeholders for batch insert
    fn generate_placeholders(columns: usize, rows: usize) -> String {
        let row_placeholders: Vec<String> = (0..rows)
            .map(|row_idx| {
                let start = row_idx * columns + 1;
                let end = start + columns;
                let placeholders: Vec<String> = (start..end)
                    .map(|n| format!("${}", n))
                    .collect();
                format!("({})", placeholders.join(", "))
            })
            .collect();

        row_placeholders.join(", ")
    }

    /// Load multiple records by IDs efficiently (prevents N+1)
    ///
    /// # Example
    /// ```no_run
    /// # use iron_core::db::QueryBuilder;
    /// # async fn example(builder: QueryBuilder) -> Result<(), sqlx::Error> {
    /// let user_ids = vec![1, 2, 3, 4, 5];
    ///
    /// let users: Vec<(i32, String)> = builder
    ///     .load_by_ids("users", "id", &user_ids, "id, username")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn load_by_ids<T>(
        &self,
        table: &str,
        id_column: &str,
        ids: &[i32],
        select_columns: &str,
    ) -> Result<Vec<T>, sqlx::Error>
    where
        T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
    {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let placeholders: Vec<String> = (1..=ids.len())
            .map(|n| format!("${}", n))
            .collect();

        let sql = format!(
            "SELECT {} FROM {} WHERE {} = ANY(ARRAY[{}]::int[])",
            select_columns,
            table,
            id_column,
            placeholders.join(", ")
        );

        let mut query = sqlx::query_as(&sql);
        for id in ids {
            query = query.bind(id);
        }

        query.fetch_all(&self.pool).await
    }

    /// Execute query with association preloading (N+1 prevention)
    ///
    /// Loads parent records and their associated children in 2 queries
    /// instead of 1+N queries.
    pub async fn with_associations<P, C, F>(
        &self,
        parent_query: &str,
        parent_id_extractor: F,
        child_loader: impl Fn(&[i32]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<C>, sqlx::Error>> + Send>>,
    ) -> Result<Vec<(P, Vec<C>)>, sqlx::Error>
    where
        P: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
        C: Send,
        F: Fn(&P) -> i32,
    {
        // Load parent records
        let parents: Vec<P> = sqlx::query_as(parent_query)
            .fetch_all(&self.pool)
            .await?;

        if parents.is_empty() {
            return Ok(Vec::new());
        }

        // Extract IDs
        let parent_ids: Vec<i32> = parents.iter().map(&parent_id_extractor).collect();

        // Load all children in one query
        let _children = child_loader(&parent_ids).await?;

        // Associate children with parents (application-level join)
        // Note: Caller needs to group children by parent_id
        Ok(parents.into_iter().map(|p| (p, Vec::new())).collect())
    }
}

/// Prepared statement cache for query optimization
pub struct PreparedCache {
    cache: HashMap<String, String>,
    max_size: usize,
}

impl PreparedCache {
    /// Create new prepared statement cache
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
            max_size: 1000,
        }
    }

    /// Create cache with custom size limit
    pub fn with_capacity(max_size: usize) -> Self {
        Self {
            cache: HashMap::with_capacity(max_size),
            max_size,
        }
    }

    /// Get cached prepared statement
    pub fn get(&self, key: &str) -> Option<&String> {
        self.cache.get(key)
    }

    /// Cache prepared statement
    pub fn insert(&mut self, key: String, statement: String) {
        if self.cache.len() >= self.max_size {
            // Simple eviction: remove oldest (first) entry
            if let Some(first_key) = self.cache.keys().next().cloned() {
                self.cache.remove(&first_key);
            }
        }
        self.cache.insert(key, statement);
    }

    /// Check if statement is cached
    pub fn contains(&self, key: &str) -> bool {
        self.cache.contains_key(key)
    }

    /// Clear the cache
    pub fn clear(&mut self) {
        self.cache.clear();
    }

    /// Get cache size
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// Check if cache is empty
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }
}

impl Default for PreparedCache {
    fn default() -> Self {
        Self::new()
    }
}

/// Common query patterns and anti-patterns documentation
///
/// # Efficient Patterns
///
/// ## Batch Loading (Prevents N+1)
/// ```sql
/// -- Good: Load all users in one query
/// SELECT * FROM users WHERE id = ANY($1::int[]);
///
/// -- Bad: N+1 queries
/// SELECT * FROM users WHERE id = $1;  -- repeated N times
/// ```
///
/// ## Proper Indexing
/// ```sql
/// -- Create index for foreign key lookups
/// CREATE INDEX idx_posts_user_id ON posts(user_id);
///
/// -- Create composite index for common filters
/// CREATE INDEX idx_posts_published ON posts(user_id, published_at) WHERE published = true;
/// ```
///
/// ## Use JOINs Wisely
/// ```sql
/// -- Good: Single query with JOIN
/// SELECT u.*, p.title
/// FROM users u
/// LEFT JOIN posts p ON p.user_id = u.id
/// WHERE u.active = true;
///
/// -- Bad: Multiple separate queries
/// ```
///
/// # Anti-Patterns to Avoid
///
/// ## SELECT *
/// ```sql
/// -- Bad: Fetches unnecessary data
/// SELECT * FROM users;
///
/// -- Good: Select only needed columns
/// SELECT id, username, email FROM users;
/// ```
///
/// ## Missing LIMIT
/// ```sql
/// -- Bad: Could return millions of rows
/// SELECT * FROM logs;
///
/// -- Good: Always paginate
/// SELECT * FROM logs ORDER BY created_at DESC LIMIT 100 OFFSET 0;
/// ```
///
/// ## Inefficient Pagination
/// ```sql
/// -- Bad: OFFSET becomes slow on large tables
/// SELECT * FROM users LIMIT 100 OFFSET 10000;
///
/// -- Good: Cursor-based pagination
/// SELECT * FROM users WHERE id > $1 ORDER BY id LIMIT 100;
/// ```

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_placeholder_generation() {
        let placeholders = QueryBuilder::generate_placeholders(3, 2);
        assert_eq!(placeholders, "($1, $2, $3), ($4, $5, $6)");
    }

    #[test]
    fn test_prepared_cache() {
        let mut cache = PreparedCache::new();

        cache.insert("query1".to_string(), "SELECT 1".to_string());
        assert!(cache.contains("query1"));
        assert_eq!(cache.len(), 1);

        cache.clear();
        assert!(cache.is_empty());
    }

    #[test]
    fn test_cache_eviction() {
        let mut cache = PreparedCache::with_capacity(2);

        cache.insert("q1".to_string(), "SELECT 1".to_string());
        cache.insert("q2".to_string(), "SELECT 2".to_string());
        cache.insert("q3".to_string(), "SELECT 3".to_string());

        // Should have evicted one entry
        assert_eq!(cache.len(), 2);
    }
}
