//! Server-side rendering (SSR) infrastructure for Leptos integration
//!
//! Provides SSR capabilities with:
//! - Server-side rendering and hydration
//! - Streaming SSR support
//! - Static asset serving
//! - Development hot reload
//! - Error boundary rendering

pub mod config;
pub mod handler;
pub mod hydration;
pub mod render;
pub mod state;

pub use config::{SsrConfig, SsrMode};
pub use handler::{create_ssr_router, leptos_routes_handler, static_handler};
pub use hydration::{HydrationData, HydrationError, HydrationResult, HydrationState};
pub use render::{render_error, render_to_stream, render_to_string, RenderResult};
pub use state::SsrState;
