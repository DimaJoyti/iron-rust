//! Database error types

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

/// Database operation result type
pub type DbResult<T> = Result<T, DbError>;

/// Database errors
#[derive(Debug, Error)]
pub enum DbError {
    /// Resource not found
    #[error("Resource not found")]
    NotFound,

    /// Unique constraint violation
    #[error("Resource already exists: {0}")]
    Conflict(String),

    /// Connection error
    #[error("Database connection error: {0}")]
    Connection(String),

    /// Query execution error
    #[error("Query error: {0}")]
    Query(String),

    /// Migration error
    #[error("Migration error: {0}")]
    Migration(String),

    /// Transaction error
    #[error("Transaction error: {0}")]
    Transaction(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    Configuration(String),

    /// Pool error
    #[error("Connection pool error: {0}")]
    Pool(String),

    /// Serialization/deserialization error
    #[error("Serialization error: {0}")]
    Serialization(String),
}

impl DbError {
    /// Get HTTP status code for this error
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Connection(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Query(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Migration(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Transaction(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Configuration(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Pool(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Serialization(_) => StatusCode::BAD_REQUEST,
        }
    }

    /// Get user-friendly error message
    pub fn user_message(&self) -> String {
        match self {
            Self::NotFound => "The requested resource was not found".to_string(),
            Self::Conflict(msg) => format!("Resource conflict: {}", msg),
            Self::Connection(_) => "Database connection unavailable".to_string(),
            Self::Query(_) => "Database query failed".to_string(),
            Self::Migration(_) => "Database migration failed".to_string(),
            Self::Transaction(_) => "Database transaction failed".to_string(),
            Self::Configuration(_) => "Database configuration error".to_string(),
            Self::Pool(_) => "Connection pool unavailable".to_string(),
            Self::Serialization(msg) => format!("Invalid data format: {}", msg),
        }
    }
}

impl From<sqlx::Error> for DbError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => Self::NotFound,
            sqlx::Error::Database(db_err) => {
                // PostgreSQL error codes
                if let Some(code) = db_err.code() {
                    match code.as_ref() {
                        // 23505: unique_violation
                        "23505" => {
                            let constraint = db_err
                                .constraint()
                                .unwrap_or("unknown")
                                .to_string();
                            return Self::Conflict(constraint);
                        }
                        // 23503: foreign_key_violation
                        "23503" => {
                            return Self::Conflict("Foreign key violation".to_string());
                        }
                        // 23514: check_violation
                        "23514" => {
                            return Self::Conflict("Check constraint violation".to_string());
                        }
                        _ => {}
                    }
                }
                Self::Query(db_err.to_string())
            }
            sqlx::Error::PoolTimedOut => Self::Pool("Connection pool timeout".to_string()),
            sqlx::Error::PoolClosed => Self::Pool("Connection pool closed".to_string()),
            sqlx::Error::Io(io_err) => Self::Connection(io_err.to_string()),
            sqlx::Error::Tls(tls_err) => Self::Connection(tls_err.to_string()),
            sqlx::Error::Migrate(migrate_err) => Self::Migration(migrate_err.to_string()),
            _ => Self::Query(err.to_string()),
        }
    }
}

impl From<sqlx::migrate::MigrateError> for DbError {
    fn from(err: sqlx::migrate::MigrateError) -> Self {
        Self::Migration(err.to_string())
    }
}

impl IntoResponse for DbError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let message = self.user_message();

        // Log internal error details in debug mode
        #[cfg(debug_assertions)]
        eprintln!("Database error: {:?}", self);

        let body = Json(json!({
            "error": {
                "message": message,
                "status": status.as_u16(),
            }
        }));

        (status, body).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_status_codes() {
        assert_eq!(DbError::NotFound.status_code(), StatusCode::NOT_FOUND);
        assert_eq!(
            DbError::Conflict("test".to_string()).status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            DbError::Connection("test".to_string()).status_code(),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[test]
    fn test_user_messages() {
        assert!(DbError::NotFound
            .user_message()
            .contains("not found"));
        assert!(DbError::Conflict("test".to_string())
            .user_message()
            .contains("conflict"));
    }
}
