//! Server function context
//!
//! Provides typed context for server functions with database pool,
//! request data, and session information.

use axum::extract::FromRef;
use leptos::use_context;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::sync::Arc;

/// Server function execution context
///
/// Provides access to shared resources like database pool,
/// request metadata, and session information.
#[derive(Clone)]
pub struct ServerContext {
    /// Database connection pool
    pub pool: PgPool,
    /// Request metadata
    pub request_meta: RequestMeta,
    /// Optional session data
    pub session: Option<Session>,
}

/// Request metadata available to server functions
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RequestMeta {
    /// Request ID for tracing
    pub request_id: String,
    /// Client IP address (if available)
    pub client_ip: Option<String>,
    /// User agent string
    pub user_agent: Option<String>,
    /// Request path
    pub path: String,
    /// Request method
    pub method: String,
}

/// Session information for authenticated users
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Session {
    /// User ID
    pub user_id: i64,
    /// Session ID
    pub session_id: String,
    /// Session creation timestamp
    pub created_at: i64,
    /// Session expiry timestamp
    pub expires_at: i64,
    /// Additional session data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl ServerContext {
    /// Create new server context
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            request_meta: RequestMeta::default(),
            session: None,
        }
    }

    /// Set request metadata
    pub fn with_request_meta(mut self, meta: RequestMeta) -> Self {
        self.request_meta = meta;
        self
    }

    /// Set session
    pub fn with_session(mut self, session: Session) -> Self {
        self.session = Some(session);
        self
    }

    /// Get database pool reference
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Get session if authenticated
    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// Require authentication, returning error if not authenticated
    pub fn require_auth(&self) -> Result<&Session, super::error::ServerFnError> {
        self.session.as_ref().ok_or_else(|| {
            super::error::ServerFnError::authentication("Authentication required")
        })
    }

    /// Check if user is authenticated
    pub fn is_authenticated(&self) -> bool {
        self.session.is_some()
    }
}

impl Default for RequestMeta {
    fn default() -> Self {
        Self {
            request_id: uuid::Uuid::new_v4().to_string(),
            client_ip: None,
            user_agent: None,
            path: String::new(),
            method: String::new(),
        }
    }
}

/// Application state for Axum integration
#[derive(Clone)]
pub struct AppState {
    /// Server context
    pub context: Arc<ServerContext>,
}

impl AppState {
    /// Create new application state
    pub fn new(pool: PgPool) -> Self {
        Self {
            context: Arc::new(ServerContext::new(pool)),
        }
    }

    /// Create with custom context
    pub fn with_context(context: ServerContext) -> Self {
        Self {
            context: Arc::new(context),
        }
    }
}

impl FromRef<AppState> for PgPool {
    fn from_ref(state: &AppState) -> PgPool {
        state.context.pool.clone()
    }
}

impl FromRef<AppState> for Arc<ServerContext> {
    fn from_ref(state: &AppState) -> Arc<ServerContext> {
        state.context.clone()
    }
}

/// Extract server context from Leptos context
///
/// Use this in server functions to access the server context:
///
/// ```rust,ignore
/// #[server(MyServerFn)]
/// pub async fn my_server_fn() -> Result<String, ServerFnError> {
///     let ctx = expect_context::<ServerContext>();
///     let pool = ctx.pool();
///     // Use pool for database queries
///     Ok("success".to_string())
/// }
/// ```
pub fn expect_context<T>() -> T
where
    T: Clone + 'static,
{
    use_context::<T>().expect("Context not found")
}

/// Try to extract server context from Leptos context
pub fn try_context<T>() -> Option<T>
where
    T: Clone + 'static,
{
    use_context::<T>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_context_creation() {
        let pool = PgPool::connect_lazy("postgresql://localhost/test").unwrap();
        let ctx = ServerContext::new(pool);

        assert!(!ctx.is_authenticated());
        assert!(ctx.session().is_none());
    }

    #[tokio::test]
    async fn test_context_with_session() {
        let pool = PgPool::connect_lazy("postgresql://localhost/test").unwrap();
        let session = Session {
            user_id: 1,
            session_id: "test-session".to_string(),
            created_at: 0,
            expires_at: 1000,
            data: None,
        };

        let ctx = ServerContext::new(pool).with_session(session);

        assert!(ctx.is_authenticated());
        assert_eq!(ctx.session().unwrap().user_id, 1);
    }

    #[tokio::test]
    async fn test_require_auth() {
        let pool = PgPool::connect_lazy("postgresql://localhost/test").unwrap();
        let ctx = ServerContext::new(pool);

        assert!(ctx.require_auth().is_err());

        let session = Session {
            user_id: 1,
            session_id: "test".to_string(),
            created_at: 0,
            expires_at: 1000,
            data: None,
        };

        let ctx = ctx.with_session(session);
        assert!(ctx.require_auth().is_ok());
    }
}
