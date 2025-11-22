//! Database integration tests
//!
//! Tests require Docker and docker-compose for test database.
//! Run: `docker-compose -f docker-compose.test.yml up -d`

mod config_tests;
mod connection_tests;
mod crud_tests;
mod pool_tests;
mod query_tests;
mod transaction_tests;

pub mod test_utils;

// Re-export test utilities
pub use test_utils::*;
