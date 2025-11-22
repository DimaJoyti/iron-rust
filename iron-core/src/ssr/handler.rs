//! Axum handlers for SSR routes
//!
//! Provides HTTP handlers for:
//! - SSR route rendering
//! - Static file serving (JS/WASM/CSS)
//! - Development hot reload
//! - Error handling

use crate::ssr::{render_error, render_to_string, SsrState};
use axum::{
    extract::{Request, State},
    http::{header, StatusCode, Uri},
    response::{Html, IntoResponse, Response},
};
use leptos::*;
use std::path::PathBuf;
use tower_http::services::fs::ServeDir;

/// Handler for Leptos SSR routes
///
/// Renders component server-side and returns HTML with hydration
pub async fn leptos_routes_handler<F, IV>(
    State(state): State<SsrState>,
    uri: Uri,
    app_fn: F,
) -> Response
where
    F: Fn() -> IV + Clone + Send + 'static,
    IV: IntoView,
{
    let url = uri.path();

    // Render component to HTML
    match render_to_string(state.leptos_options.clone(), app_fn, url).await {
        Ok(result) => {
            // Build response with headers
            let mut response = Html(result.html).into_response();

            // Set status code
            *response.status_mut() = StatusCode::from_u16(result.status).unwrap_or(StatusCode::OK);

            // Add custom headers
            let headers = response.headers_mut();
            for (name, value) in result.headers {
                if let (Ok(name), Ok(value)) = (
                    header::HeaderName::from_bytes(name.as_bytes()),
                    header::HeaderValue::from_str(&value),
                ) {
                    headers.insert(name, value);
                }
            }

            response
        }
        Err(e) => {
            eprintln!("SSR rendering error: {}", e);
            let error = render_error(500, "Internal Server Error");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Html(error.html),
            )
                .into_response()
        }
    }
}

/// Handler for static files (JS, WASM, CSS)
///
/// Serves compiled frontend assets with proper MIME types
pub async fn static_handler(State(state): State<SsrState>, req: Request) -> Response {
    let uri = req.uri();
    let path = uri.path().trim_start_matches('/').to_string();

    // Security: prevent path traversal
    if path.contains("..") {
        return (StatusCode::BAD_REQUEST, "Invalid path").into_response();
    }

    // Determine root directory based on path
    let root = if path.starts_with("pkg/") || path.ends_with(".wasm") || path.ends_with(".js") {
        PathBuf::from(&state.leptos_options.site_root)
    } else {
        PathBuf::from(&state.leptos_options.site_root)
    };

    // Serve file using ServeDir
    let serve_dir = ServeDir::new(&root);
    let service = tower::ServiceBuilder::new().service(serve_dir);

    match tower::ServiceExt::oneshot(service, req).await {
        Ok(response) => {
            // Add WASM MIME type if needed
            let mut response = response.into_response();
            if path.ends_with(".wasm") {
                response.headers_mut().insert(
                    header::CONTENT_TYPE,
                    header::HeaderValue::from_static("application/wasm"),
                );
            }
            response
        }
        Err(err) => {
            eprintln!("Static file error: {}", err);
            (StatusCode::NOT_FOUND, "File not found").into_response()
        }
    }
}

/// Create SSR router with all handlers
///
/// # Example
/// ```rust,ignore
/// use axum::Router;
/// use iron_core::ssr::{SsrState, create_ssr_router};
///
/// let state = SsrState::new(ssr_config);
/// let router = create_ssr_router(state, || view! { <App /> });
/// ```
pub fn create_ssr_router<F, IV>(state: SsrState, app_fn: F) -> axum::Router
where
    F: Fn() -> IV + Clone + Send + 'static,
    IV: IntoView,
{
    axum::Router::new()
        .fallback(move |state, uri| leptos_routes_handler(state, uri, app_fn.clone()))
        .route(
            "/pkg/*path",
            axum::routing::get(static_handler),
        )
        .with_state(state)
}

/// Development hot reload WebSocket handler
///
/// Notifies client of file changes during development
#[cfg(feature = "hot-reload")]
pub async fn hot_reload_handler(
    ws: axum::extract::ws::WebSocketUpgrade,
) -> impl IntoResponse {
    ws.on_upgrade(|mut socket| async move {
        use axum::extract::ws::Message;

        // Send initial connection message
        let _ = socket
            .send(Message::Text("Hot reload connected".to_string()))
            .await;

        // In production, integrate with file watcher
        // For now, just keep connection alive
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
            if socket.send(Message::Ping(vec![])).await.is_err() {
                break;
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ssr::SsrConfig;

    #[test]
    fn test_create_router() {
        let config = SsrConfig::development();
        let state = SsrState::new(config);

        let _router = create_ssr_router(state, || {
            view! {
                <div>"Test"</div>
            }
        });

        // Router created successfully
    }
}
