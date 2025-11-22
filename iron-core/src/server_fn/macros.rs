//! Helper macros for server functions
//!
//! Provides convenience macros for common server function patterns
//! and context access.

/// Extract server context or return early with error
///
/// # Example
///
/// ```rust,ignore
/// #[server(MyFn)]
/// pub async fn my_fn() -> Result<(), ServerFnError> {
///     let ctx = server_context!()?;
///     let pool = ctx.pool();
///     Ok(())
/// }
/// ```
#[macro_export]
macro_rules! server_context {
    () => {{
        $crate::server_fn::context::try_context::<$crate::server_fn::context::ServerContext>()
            .ok_or_else(|| {
                $crate::server_fn::error::ServerFnError::internal("Server context not available")
            })
    }};
}

/// Require authentication or return early with error
///
/// # Example
///
/// ```rust,ignore
/// #[server(SecureFn)]
/// pub async fn secure_fn() -> Result<(), ServerFnError> {
///     let session = require_auth!()?;
///     let user_id = session.user_id;
///     Ok(())
/// }
/// ```
#[macro_export]
macro_rules! require_auth {
    () => {{
        let ctx = $crate::server_context!()?;
        ctx.require_auth().map(|s| s.clone())
    }};
}

/// Get database pool from server context
///
/// # Example
///
/// ```rust,ignore
/// #[server(DbFn)]
/// pub async fn db_fn() -> Result<(), ServerFnError> {
///     let pool = db_pool!()?;
///     sqlx::query!("SELECT 1").fetch_one(&pool).await?;
///     Ok(())
/// }
/// ```
#[macro_export]
macro_rules! db_pool {
    () => {{
        $crate::server_context!().map(|ctx| ctx.pool().clone())
    }};
}

/// Execute database query with automatic error conversion
///
/// # Example
///
/// ```rust,ignore
/// #[server(GetUser)]
/// pub async fn get_user(id: i64) -> Result<User, ServerFnError> {
///     let pool = db_pool!()?;
///     db_query! {
///         sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
///             .fetch_one(&pool)
///             .await
///     }
/// }
/// ```
#[macro_export]
macro_rules! db_query {
    ($expr:expr) => {{
        $expr.map_err(|e: sqlx::Error| -> $crate::server_fn::error::ServerFnError { e.into() })
    }};
}

/// Validate input and return error if validation fails
///
/// # Example
///
/// ```rust,ignore
/// #[server(CreateUser)]
/// pub async fn create_user(email: String) -> Result<(), ServerFnError> {
///     validate!(email.contains('@'), "Invalid email format");
///     validate!(email.len() <= 255, "Email too long");
///     Ok(())
/// }
/// ```
#[macro_export]
macro_rules! validate {
    ($condition:expr, $message:expr) => {
        if !$condition {
            return Err($crate::server_fn::error::ServerFnError::validation($message));
        }
    };
}

/// Transaction helper macro
///
/// # Example
///
/// ```rust,ignore
/// #[server(TransferFunds)]
/// pub async fn transfer_funds(from: i64, to: i64, amount: i64) -> Result<(), ServerFnError> {
///     let pool = db_pool!()?;
///     transaction!(pool, |tx| {
///         sqlx::query!("UPDATE accounts SET balance = balance - $1 WHERE id = $2", amount, from)
///             .execute(&mut *tx)
///             .await?;
///         sqlx::query!("UPDATE accounts SET balance = balance + $1 WHERE id = $2", amount, to)
///             .execute(&mut *tx)
///             .await?;
///         Ok(())
///     })
/// }
/// ```
#[macro_export]
macro_rules! transaction {
    ($pool:expr, |$tx:ident| $body:expr) => {{
        let mut $tx = $pool
            .begin()
            .await
            .map_err(|e: sqlx::Error| -> $crate::server_fn::error::ServerFnError { e.into() })?;

        let result: Result<_, $crate::server_fn::error::ServerFnError> = async { $body }.await;

        match result {
            Ok(value) => {
                $tx.commit()
                    .await
                    .map_err(|e: sqlx::Error| -> $crate::server_fn::error::ServerFnError {
                        e.into()
                    })?;
                Ok(value)
            }
            Err(e) => {
                let _ = $tx.rollback().await;
                Err(e)
            }
        }
    }};
}

#[cfg(test)]
mod tests {
    // Note: These macros are tested through integration tests
    // as they require the full server function infrastructure
}
