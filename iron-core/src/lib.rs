//! Iron Core - Runtime and routing for the Iron web framework

pub mod config;
pub mod db;
pub mod hot_reload;
pub mod router;
pub mod server;
pub mod server_fn;
pub mod ssr;

pub use config::IronConfig;
pub use server::IronServer;

/// Iron framework version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
