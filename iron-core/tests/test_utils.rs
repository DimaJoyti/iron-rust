//! Test utilities for Iron routing tests

use axum::{
    body::Body,
    extract::Path,
    http::Response,
    response::{Html, IntoResponse},
    routing::get,
    Router,
};

/// Create a test router with example routes
pub fn create_test_router() -> Router {
    Router::new()
        .route("/", get(home_handler))
        .route("/about", get(about_handler))
        .route("/users/:id", get(user_handler))
        .route("/blog/:slug", get(blog_handler))
        .route("/shop/:category/:id", get(shop_handler))
}

/// Home page handler
async fn home_handler() -> impl IntoResponse {
    Html("<h1>Home Page</h1>")
}

/// About page handler
async fn about_handler() -> impl IntoResponse {
    Html("<h1>About Page</h1>")
}

/// User profile handler
async fn user_handler(Path(id): Path<String>) -> impl IntoResponse {
    Html(format!("<h1>User: {}</h1>", id))
}

/// Blog post handler
async fn blog_handler(Path(slug): Path<String>) -> impl IntoResponse {
    Html(format!("<h1>Blog Post: {}</h1>", slug))
}

/// Shop product handler
async fn shop_handler(Path((category, id)): Path<(String, String)>) -> impl IntoResponse {
    Html(format!("<h1>Product: {} in {}</h1>", id, category))
}

/// Read response body as string
pub async fn read_body(response: Response<Body>) -> String {
    let body = response.into_body();
    let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Helper to make test requests
pub struct TestRequest {
    uri: String,
    method: String,
}

impl TestRequest {
    pub fn get(uri: &str) -> Self {
        Self {
            uri: uri.to_string(),
            method: "GET".to_string(),
        }
    }

    #[allow(dead_code)]
    pub fn post(uri: &str) -> Self {
        Self {
            uri: uri.to_string(),
            method: "POST".to_string(),
        }
    }

    pub async fn send(self, app: Router) -> TestResponse {
        use axum::http::Request;
        use tower::ServiceExt;

        let request = Request::builder()
            .method(self.method.as_str())
            .uri(self.uri)
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        TestResponse { response }
    }
}

/// Test response wrapper
pub struct TestResponse {
    response: Response<Body>,
}

impl TestResponse {
    pub fn status(&self) -> axum::http::StatusCode {
        self.response.status()
    }

    pub async fn text(self) -> String {
        read_body(self.response).await
    }

    #[allow(dead_code)]
    pub fn assert_status(&self, expected: axum::http::StatusCode) {
        assert_eq!(
            self.status(),
            expected,
            "Expected status {}, got {}",
            expected,
            self.status()
        );
    }

    pub async fn assert_contains(self, needle: &str) {
        let body = self.text().await;
        assert!(
            body.contains(needle),
            "Response body does not contain '{}'\nBody: {}",
            needle,
            body
        );
    }
}

#[cfg(test)]
mod test_utils_tests {
    use super::*;
    use axum::http::StatusCode;

    #[tokio::test]
    async fn test_helper_get_request() {
        let app = create_test_router();
        let response = TestRequest::get("/").send(app).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_helper_assert_contains() {
        let app = create_test_router();
        let response = TestRequest::get("/").send(app).await;
        response.assert_contains("Home").await;
    }

    #[tokio::test]
    async fn test_read_body() {
        let app = create_test_router();
        let response = TestRequest::get("/about").send(app).await;
        let body = response.text().await;
        assert!(body.contains("About"));
    }
}
