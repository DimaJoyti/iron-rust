//! SSR (Server-Side Rendering) Test Suite
//!
//! Comprehensive testing for Leptos SSR implementation with Axum integration.
//!
//! ## Test Modules
//!
//! - `rendering_tests`: Component SSR rendering tests
//! - `server_fn_tests`: Server function invocation and handling
//! - `hydration_tests`: Client-side hydration and state management
//! - `integration_tests`: Full SSR request/response flow
//! - `component_tests`: Component lifecycle and behavior
//! - `performance_tests`: Benchmarks and performance profiling
//! - `test_utils`: Shared utilities and test fixtures

pub mod test_utils;
pub mod rendering_tests;
pub mod server_fn_tests;
pub mod hydration_tests;
pub mod integration_tests;
pub mod component_tests;
pub mod performance_tests;

/// Re-export common test utilities
pub use test_utils::*;
