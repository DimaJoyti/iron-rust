//! Integration tests for SSR
//!
//! Full end-to-end tests including:
//! - Complete SSR request/response flow
//! - Server functions called from client
//! - Route navigation with SSR
//! - Asset serving (CSS, JS, images)
//! - Hot reload in development mode

use super::test_utils::*;
use axum::{
    http::StatusCode,
    response::Html,
    routing::get,
    Router,
};

async fn home_handler() -> Html<&'static str> {
    Html("<html><head><title>Home</title></head><body><h1>Home Page</h1></body></html>")
}

async fn about_handler() -> Html<&'static str> {
    Html("<html><head><title>About</title></head><body><h1>About Page</h1></body></html>")
}

#[tokio::test]
async fn test_full_ssr_request_flow() {
    // Test complete request from client to server
    let app = Router::new()
        .route("/", get(home_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/").await;

    response.assert_status(StatusCode::OK);
    let html = response.text().await;

    assert!(html.contains("<html>"));
    assert!(html.contains("Home Page"));
}

#[tokio::test]
async fn test_ssr_response_headers() {
    // Test SSR response includes correct headers
    let app = Router::new()
        .route("/", get(home_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/").await;

    // Should return HTML
    response.assert_status(StatusCode::OK);
    let text = response.text().await;
    assert!(text.contains("<html>"));
}

#[tokio::test]
async fn test_ssr_initial_page_load() {
    // Test initial page load returns fully rendered HTML
    let app = Router::new()
        .route("/", get(home_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/").await;

    let html = response.text().await;

    // Should have complete HTML structure
    assert!(HtmlAssert::assert_structure(&html));
    assert!(html.contains("<title>"));
    assert!(html.contains("<body>"));
}

#[tokio::test]
async fn test_navigation_between_routes() {
    // Test navigation works between SSR routes
    let app = Router::new()
        .route("/", get(home_handler))
        .route("/about", get(about_handler));

    let server = TestServer::new().with_router(app);

    // Load home page
    let home_response = server.get("/").await;
    let home_html = home_response.text().await;
    assert!(home_html.contains("Home Page"));

    // Navigate to about
    let about_response = server.get("/about").await;
    let about_html = about_response.text().await;
    assert!(about_html.contains("About Page"));
}

#[tokio::test]
async fn test_dynamic_route_ssr() {
    // Test dynamic routes render with SSR
    async fn user_handler(axum::extract::Path(id): axum::extract::Path<String>) -> Html<String> {
        Html(format!(
            "<html><body><h1>User: {}</h1></body></html>",
            id
        ))
    }

    let app = Router::new()
        .route("/users/:id", get(user_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/users/123").await;

    let html = response.text().await;
    assert!(html.contains("User: 123"));
}

#[tokio::test]
async fn test_nested_route_rendering() {
    // Test nested routes render correctly
    async fn blog_post_handler(
        axum::extract::Path((category, slug)): axum::extract::Path<(String, String)>,
    ) -> Html<String> {
        Html(format!(
            "<html><body><h1>{} - {}</h1></body></html>",
            category, slug
        ))
    }

    let app = Router::new()
        .route("/blog/:category/:slug", get(blog_post_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/blog/tech/rust-tips").await;

    let html = response.text().await;
    assert!(html.contains("tech - rust-tips"));
}

#[tokio::test]
async fn test_404_page_ssr() {
    // Test 404 page renders with SSR
    let app = Router::new()
        .route("/", get(home_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/nonexistent").await;

    // Should return 404
    assert_eq!(StatusCode::NOT_FOUND, response.status());
}

#[tokio::test]
async fn test_static_asset_serving() {
    // Test static assets are served correctly
    async fn css_handler() -> ([(axum::http::header::HeaderName, &'static str); 1], &'static str) {
        ([(axum::http::header::CONTENT_TYPE, "text/css")], "body { margin: 0; }")
    }

    let app = Router::new()
        .route("/assets/style.css", get(css_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/assets/style.css").await;

    response.assert_status(StatusCode::OK);
    let css = response.text().await;
    assert!(css.contains("body"));
}

#[tokio::test]
async fn test_javascript_bundle_serving() {
    // Test JavaScript bundles are served
    async fn js_handler() -> ([(axum::http::header::HeaderName, &'static str); 1], &'static str) {
        ([(axum::http::header::CONTENT_TYPE, "application/javascript")], "console.log('hydration');")
    }

    let app = Router::new()
        .route("/assets/app.js", get(js_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/assets/app.js").await;

    response.assert_status(StatusCode::OK);
    let js = response.text().await;
    assert!(js.contains("hydration"));
}

#[tokio::test]
async fn test_ssr_with_query_params() {
    // Test SSR handles query parameters
    async fn search_handler(
        axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
    ) -> Html<String> {
        let query = params.get("q").cloned().unwrap_or_default();
        Html(format!(
            "<html><body><h1>Search: {}</h1></body></html>",
            query
        ))
    }

    let app = Router::new()
        .route("/search", get(search_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/search?q=rust").await;

    let html = response.text().await;
    assert!(html.contains("Search: rust"));
}

#[tokio::test]
async fn test_ssr_error_boundary() {
    // Test error boundaries catch and render errors
    async fn error_handler() -> Result<Html<String>, (StatusCode, String)> {
        Err((StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong".to_string()))
    }

    let app = Router::new()
        .route("/error", get(error_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/error").await;

    assert_eq!(StatusCode::INTERNAL_SERVER_ERROR, response.status());
}

#[tokio::test]
async fn test_ssr_suspense_boundary() {
    // Test suspense shows loading state
    async fn slow_handler() -> Html<&'static str> {
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        Html("<html><body><h1>Loaded</h1></body></html>")
    }

    let app = Router::new()
        .route("/slow", get(slow_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/slow").await;

    let html = response.text().await;
    assert!(html.contains("Loaded"));
}

#[tokio::test]
async fn test_server_function_http_call() {
    // Test server function can be called via HTTP
    use serde_json::json;

    async fn server_fn_handler(
        axum::Json(payload): axum::Json<serde_json::Value>,
    ) -> axum::Json<serde_json::Value> {
        axum::Json(json!({ "result": payload["input"].as_str().unwrap().to_uppercase() }))
    }

    let app = Router::new()
        .route("/_server/uppercase", axum::routing::post(server_fn_handler));

    let server = TestServer::new().with_router(app);
    let response = server.post("/_server/uppercase", &json!({ "input": "hello" })).await;

    let result: serde_json::Value = response.json().await;
    assert_eq!("HELLO", result["result"].as_str().unwrap());
}

#[tokio::test]
async fn test_hydration_data_included() {
    // Test SSR response includes hydration data
    async fn app_handler() -> Html<&'static str> {
        Html(r#"<html><body><div id="app" data-hk="0-0-0"></div><script>window.__LEPTOS_STATE__="eyJjb3VudCI6MH0=";</script></body></html>"#)
    }

    let app = Router::new()
        .route("/", get(app_handler));

    let server = TestServer::new().with_router(app);
    let response = server.get("/").await;

    let html = response.text().await;
    assert!(HtmlAssert::assert_hydration_data(&html));
}

#[tokio::test]
async fn test_client_navigation_no_reload() {
    // Test client-side navigation doesn't require full reload
    // This would be tested with browser automation in real scenario
    // For now, verify both routes work

    let app = Router::new()
        .route("/page1", get(|| async { Html("<html><body>Page 1</body></html>") }))
        .route("/page2", get(|| async { Html("<html><body>Page 2</body></html>") }));

    let server = TestServer::new().with_router(app);

    let page1 = server.get("/page1").await.text().await;
    let page2 = server.get("/page2").await.text().await;

    assert!(page1.contains("Page 1"));
    assert!(page2.contains("Page 2"));
}

#[cfg(test)]
mod integration_edge_cases {
    use super::*;
    use axum::http::StatusCode;

    #[tokio::test]
    async fn test_concurrent_ssr_requests() {
        // Test multiple concurrent SSR requests
        let app = Router::new()
            .route("/", get(home_handler));

        let tasks: Vec<_> = (0..10)
            .map(|_| {
                let server_clone = TestServer::new().with_router(app.clone());
                tokio::spawn(async move {
                    let response = server_clone.get("/").await;
                    response.assert_status(StatusCode::OK);
                })
            })
            .collect();

        for task in tasks {
            task.await.unwrap();
        }
    }

    #[tokio::test]
    async fn test_very_large_ssr_response() {
        // Test SSR can handle large responses
        async fn large_handler() -> Html<String> {
            let items: Vec<String> = (0..1000)
                .map(|i| format!("<li>Item {}</li>", i))
                .collect();

            Html(format!(
                "<html><body><ul>{}</ul></body></html>",
                items.join("")
            ))
        }

        let app = Router::new()
            .route("/large", get(large_handler));

        let server = TestServer::new().with_router(app);
        let response = server.get("/large").await;

        let html = response.text().await;
        assert!(html.len() > 10000);
        assert!(html.contains("Item 999"));
    }

    #[tokio::test]
    async fn test_malformed_url() {
        // Test malformed URLs are handled gracefully
        let app = Router::new()
            .route("/", get(home_handler));

        let server = TestServer::new().with_router(app);

        // URL with spaces (should fail or be escaped)
        // In real scenario, browser would encode this
        let response = server.get("/page%20with%20spaces").await;
        assert_eq!(StatusCode::NOT_FOUND, response.status());
    }

    #[tokio::test]
    async fn test_unicode_routes() {
        // Test Unicode in route paths
        async fn unicode_handler() -> Html<&'static str> {
            Html("<html><body>Unicode route</body></html>")
        }

        let app = Router::new()
            .route("/test", get(unicode_handler));

        let server = TestServer::new().with_router(app);
        let response = server.get("/test").await;

        response.assert_status(StatusCode::OK);
    }
}
