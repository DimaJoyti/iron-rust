//! Server functions module
//!
//! Type-safe server functions for client-server communication in the Iron framework.
//!
//! # Overview
//!
//! Server functions provide a type-safe way to call server-side code from the client,
//! with automatic serialization, error handling, and context injection.
//!
//! # Basic Usage
//!
//! ```rust,ignore
//! use iron_core::server_fn::prelude::*;
//!
//! #[server(GetUser)]
//! pub async fn get_user(id: i64) -> Result<User, ServerFnError> {
//!     let pool = db_pool!()?;
//!
//!     db_query! {
//!         sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
//!             .fetch_one(&pool)
//!             .await
//!     }
//! }
//! ```
//!
//! # With Authentication
//!
//! ```rust,ignore
//! #[server(GetProfile)]
//! pub async fn get_profile() -> Result<Profile, ServerFnError> {
//!     let session = require_auth!()?;
//!     let pool = db_pool!()?;
//!
//!     db_query! {
//!         sqlx::query_as!(Profile,
//!             "SELECT * FROM profiles WHERE user_id = $1",
//!             session.user_id
//!         )
//!         .fetch_one(&pool)
//!         .await
//!     }
//! }
//! ```
//!
//! # With Transactions
//!
//! ```rust,ignore
//! #[server(TransferFunds)]
//! pub async fn transfer_funds(from: i64, to: i64, amount: i64) -> Result<(), ServerFnError> {
//!     validate!(amount > 0, "Amount must be positive");
//!
//!     let pool = db_pool!()?;
//!
//!     transaction!(pool, |tx| {
//!         sqlx::query!(
//!             "UPDATE accounts SET balance = balance - $1 WHERE id = $2",
//!             amount, from
//!         )
//!         .execute(&mut *tx)
//!         .await?;
//!
//!         sqlx::query!(
//!             "UPDATE accounts SET balance = balance + $1 WHERE id = $2",
//!             amount, to
//!         )
//!         .execute(&mut *tx)
//!         .await?;
//!
//!         Ok(())
//!     })
//! }
//! ```

pub mod context;
pub mod error;
pub mod macros;
pub mod registry;

pub use context::{AppState, RequestMeta, ServerContext, Session};
pub use error::{ErrorKind, ServerFnError, ServerFnResult};
pub use registry::{global_registry, ServerFnRegistry};

/// Re-export Leptos server function attribute
pub use leptos::server;

/// Prelude for server functions
pub mod prelude {
    pub use super::{
        context::{expect_context, try_context, RequestMeta, ServerContext, Session},
        error::{ErrorKind, ServerFnError, ServerFnResult},
        server,
    };

    // Re-export commonly used macros
    pub use crate::{db_pool, db_query, require_auth, server_context, transaction, validate};

    // Re-export database types
    pub use crate::db::{DbError, DbResult, PgPool, Repository};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_module_exports() {
        // Verify module structure is correct
        let _ctx = ServerContext::new(
            sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap(),
        );
        let _err = ServerFnError::internal("test");
        let _registry = ServerFnRegistry::new();
    }
}
