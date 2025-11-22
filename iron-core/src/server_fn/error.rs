//! Server function error types
//!
//! Provides error types for server function execution with proper
//! serialization for client-server communication.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Result type for server functions
pub type ServerFnResult<T> = Result<T, ServerFnError>;

/// Server function error with serialization support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerFnError {
    /// Error kind for categorization
    pub kind: ErrorKind,
    /// Human-readable error message
    pub message: String,
    /// Optional error code for programmatic handling
    pub code: Option<String>,
    /// Additional context data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<serde_json::Value>,
}

/// Error categories for server functions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// Database operation failed
    Database,
    /// Authentication required or failed
    Authentication,
    /// Authorization/permission denied
    Authorization,
    /// Invalid input validation
    Validation,
    /// Resource not found
    NotFound,
    /// External service error
    External,
    /// Rate limiting
    RateLimit,
    /// Internal server error
    Internal,
    /// Serialization/deserialization error
    Serialization,
}

impl ServerFnError {
    /// Create new server function error
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            code: None,
            context: None,
        }
    }

    /// Set error code
    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Add context data
    pub fn with_context(mut self, context: serde_json::Value) -> Self {
        self.context = Some(context);
        self
    }

    /// Create database error
    pub fn database(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Database, message)
    }

    /// Create authentication error
    pub fn authentication(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Authentication, message)
    }

    /// Create authorization error
    pub fn authorization(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Authorization, message)
    }

    /// Create validation error
    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Validation, message)
    }

    /// Create not found error
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::NotFound, message)
    }

    /// Create internal error
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Internal, message)
    }
}

impl fmt::Display for ServerFnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.message)?;
        if let Some(code) = &self.code {
            write!(f, " ({})", code)?;
        }
        Ok(())
    }
}

impl std::error::Error for ServerFnError {}

// Conversion from database errors
impl From<crate::db::DbError> for ServerFnError {
    fn from(err: crate::db::DbError) -> Self {
        use crate::db::DbError;

        match err {
            DbError::NotFound => {
                ServerFnError::not_found("Resource not found")
            }
            DbError::Conflict(msg) => {
                ServerFnError::validation(msg).with_code("conflict")
            }
            DbError::Connection(msg) => {
                ServerFnError::database(format!("Connection error: {}", msg))
            }
            DbError::Query(msg) => {
                ServerFnError::database(format!("Query error: {}", msg))
            }
            DbError::Migration(msg) => {
                ServerFnError::internal(format!("Migration error: {}", msg))
            }
            DbError::Transaction(msg) => {
                ServerFnError::internal(format!("Transaction error: {}", msg))
            }
            DbError::Configuration(msg) => {
                ServerFnError::internal(format!("Configuration error: {}", msg))
            }
            DbError::Pool(msg) => {
                ServerFnError::database(format!("Pool error: {}", msg))
            }
            DbError::Serialization(msg) => {
                ServerFnError::new(ErrorKind::Serialization, msg)
            }
        }
    }
}

// Conversion from SQLx errors
impl From<sqlx::Error> for ServerFnError {
    fn from(err: sqlx::Error) -> Self {
        ServerFnError::database(err.to_string())
    }
}

// Conversion from serde_json errors
impl From<serde_json::Error> for ServerFnError {
    fn from(err: serde_json::Error) -> Self {
        ServerFnError::new(ErrorKind::Serialization, err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let err = ServerFnError::database("Connection failed");
        assert_eq!(err.kind, ErrorKind::Database);
        assert_eq!(err.message, "Connection failed");
    }

    #[test]
    fn test_error_with_code() {
        let err = ServerFnError::validation("Invalid email")
            .with_code("invalid_email");
        assert_eq!(err.code, Some("invalid_email".to_string()));
    }

    #[test]
    fn test_error_serialization() {
        let err = ServerFnError::not_found("User not found")
            .with_code("user_not_found");

        let json = serde_json::to_string(&err).unwrap();
        let deserialized: ServerFnError = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.kind, ErrorKind::NotFound);
        assert_eq!(deserialized.message, "User not found");
        assert_eq!(deserialized.code, Some("user_not_found".to_string()));
    }
}
