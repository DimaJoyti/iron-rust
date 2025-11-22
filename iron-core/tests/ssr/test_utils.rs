//! Test utilities and fixtures for SSR testing
//!
//! Provides common test infrastructure including:
//! - Mock SSR server setup
//! - Test database fixtures
//! - Component test harness
//! - HTTP client utilities
//! - HTML/JSON assertion helpers

use axum::{
    body::Body,
    http::{Request, Response, StatusCode},
    Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Transaction};
use std::collections::HashMap;
use tower::ServiceExt;

/// Test server builder for SSR applications
pub struct TestServer {
    router: Router,
    pool: Option<PgPool>,
}

impl TestServer {
    /// Create new test server
    pub fn new() -> Self {
        Self {
            router: Router::new(),
            pool: None,
        }
    }

    /// Add router to test server
    pub fn with_router(mut self, router: Router) -> Self {
        self.router = router;
        self
    }

    /// Add database pool to test server
    pub fn with_pool(mut self, pool: PgPool) -> Self {
        self.pool = Some(pool);
        self
    }

    /// Send GET request
    pub async fn get(&self, uri: &str) -> TestResponse {
        self.request("GET", uri, Body::empty()).await
    }

    /// Send POST request with JSON body
    pub async fn post<T: Serialize>(&self, uri: &str, body: &T) -> TestResponse {
        let json = serde_json::to_string(body).unwrap();
        let body = Body::from(json);
        self.request("POST", uri, body).await
    }

    /// Send custom request
    pub async fn request(&self, method: &str, uri: &str, body: Body) -> TestResponse {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(body)
            .unwrap();

        let response = self.router.clone().oneshot(request).await.unwrap();
        TestResponse::new(response)
    }
}

impl Default for TestServer {
    fn default() -> Self {
        Self::new()
    }
}

/// Test response wrapper with helper methods
pub struct TestResponse {
    response: Response<Body>,
}

impl TestResponse {
    pub fn new(response: Response<Body>) -> Self {
        Self { response }
    }

    /// Get status code
    pub fn status(&self) -> StatusCode {
        self.response.status()
    }

    /// Assert status code
    pub fn assert_status(&self, expected: StatusCode) -> &Self {
        assert_eq!(
            self.status(),
            expected,
            "Expected status {}, got {}",
            expected,
            self.status()
        );
        self
    }

    /// Get response body as bytes
    pub async fn bytes(self) -> Vec<u8> {
        let body = self.response.into_body();
        axum::body::to_bytes(body, usize::MAX)
            .await
            .unwrap()
            .to_vec()
    }

    /// Get response body as text
    pub async fn text(self) -> String {
        String::from_utf8(self.bytes().await).unwrap()
    }

    /// Get response body as JSON
    pub async fn json<T: for<'de> Deserialize<'de>>(self) -> T {
        let bytes = self.bytes().await;
        serde_json::from_slice(&bytes).unwrap()
    }

    /// Assert response contains text
    pub async fn assert_contains(self, needle: &str) -> Self {
        let text = self.text().await;
        assert!(
            text.contains(needle),
            "Response does not contain '{}'\nResponse: {}",
            needle,
            text
        );
        Self::new(Response::new(Body::from(text)))
    }

    /// Assert response doesn't contain text
    pub async fn assert_not_contains(self, needle: &str) -> Self {
        let text = self.text().await;
        assert!(
            !text.contains(needle),
            "Response should not contain '{}'\nResponse: {}",
            needle,
            text
        );
        Self::new(Response::new(Body::from(text)))
    }
}

/// Mock database for testing
pub struct TestDatabase {
    pool: PgPool,
}

impl TestDatabase {
    /// Create test database from environment
    pub async fn new() -> Self {
        dotenvy::from_filename(".env.test").ok();
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set in .env.test");

        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
            .expect("Failed to connect to test database");

        Self { pool }
    }

    /// Get database pool
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Begin transaction for test isolation
    pub async fn begin(&self) -> Transaction<'_, Postgres> {
        self.pool.begin().await.unwrap()
    }

    /// Execute SQL and return affected rows
    pub async fn execute(&self, sql: &str) -> u64 {
        sqlx::query(sql)
            .execute(&self.pool)
            .await
            .unwrap()
            .rows_affected()
    }

    /// Clean all tables (for test cleanup)
    pub async fn clean_all(&self) {
        self.execute("TRUNCATE TABLE users CASCADE").await;
        // Add other tables as needed
    }
}

/// Component test harness
pub struct ComponentTestHarness {
    html: String,
}

impl ComponentTestHarness {
    /// Create harness from rendered HTML
    pub fn new(html: String) -> Self {
        Self { html }
    }

    /// Assert element exists with CSS selector (simplified)
    pub fn assert_element_exists(&self, tag: &str) -> &Self {
        assert!(
            self.html.contains(&format!("<{}", tag)),
            "Element <{}> not found in HTML",
            tag
        );
        self
    }

    /// Assert element has attribute
    pub fn assert_attribute(&self, tag: &str, attr: &str, value: &str) -> &Self {
        let pattern = format!("<{} {}=\"{}\"", tag, attr, value);
        assert!(
            self.html.contains(&pattern),
            "Element <{}> with {}=\"{}\" not found",
            tag,
            attr,
            value
        );
        self
    }

    /// Assert text content exists
    pub fn assert_text(&self, text: &str) -> &Self {
        assert!(
            self.html.contains(text),
            "Text '{}' not found in HTML",
            text
        );
        self
    }

    /// Get HTML output
    pub fn html(&self) -> &str {
        &self.html
    }
}

/// HTTP client for testing server functions
pub struct TestClient {
    base_url: String,
}

impl TestClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
        }
    }

    /// Call server function
    pub async fn call_server_fn<I: Serialize, O: for<'de> Deserialize<'de>>(
        &self,
        fn_name: &str,
        _input: &I,
    ) -> Result<O, String> {
        // Simulate server function call
        // In real implementation, this would make HTTP request to /_server/{fn_name}
        let url = format!("{}/_server/{}", self.base_url, fn_name);

        // Mock implementation - would use reqwest in real code
        Err(format!("Server function {} not implemented yet", url))
    }
}

/// HTML assertion helpers
pub struct HtmlAssert;

impl HtmlAssert {
    /// Assert HTML is valid (basic check)
    pub fn assert_valid_html(html: &str) -> bool {
        html.contains("<!DOCTYPE") || html.contains("<html")
    }

    /// Assert HTML has proper structure
    pub fn assert_structure(html: &str) -> bool {
        html.contains("<html") && html.contains("<head") && html.contains("<body")
    }

    /// Assert HTML contains hydration data
    pub fn assert_hydration_data(html: &str) -> bool {
        html.contains("data-hk=") || html.contains("__LEPTOS_")
    }

    /// Count occurrences of element
    pub fn count_elements(html: &str, tag: &str) -> usize {
        html.matches(&format!("<{}>", tag)).count()
    }
}

/// State serialization helpers
pub struct StateSerializer;

impl StateSerializer {
    /// Serialize state to JSON
    pub fn serialize<T: Serialize>(state: &T) -> String {
        serde_json::to_string(state).unwrap()
    }

    /// Deserialize state from JSON
    pub fn deserialize<T: for<'de> Deserialize<'de>>(json: &str) -> T {
        serde_json::from_str(json).unwrap()
    }

    /// Serialize for hydration (base64 encoded)
    pub fn serialize_for_hydration<T: Serialize>(state: &T) -> String {
        let json = Self::serialize(state);
        base64::Engine::encode(&base64::engine::general_purpose::STANDARD, json.as_bytes())
    }

    /// Deserialize from hydration data
    pub fn deserialize_from_hydration<T: for<'de> Deserialize<'de>>(encoded: &str) -> T {
        let bytes = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, encoded).unwrap();
        let json = String::from_utf8(bytes).unwrap();
        Self::deserialize(&json)
    }
}

/// Performance measurement utilities
pub struct PerformanceMonitor {
    measurements: HashMap<String, Vec<std::time::Duration>>,
}

impl PerformanceMonitor {
    pub fn new() -> Self {
        Self {
            measurements: HashMap::new(),
        }
    }

    /// Measure execution time of function
    pub async fn measure<F, Fut, R>(&mut self, name: &str, f: F) -> R
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = R>,
    {
        let start = std::time::Instant::now();
        let result = f().await;
        let duration = start.elapsed();

        self.measurements
            .entry(name.to_string())
            .or_insert_with(Vec::new)
            .push(duration);

        result
    }

    /// Get average time for measurement
    pub fn average(&self, name: &str) -> Option<std::time::Duration> {
        self.measurements.get(name).map(|times| {
            let total: std::time::Duration = times.iter().sum();
            total / times.len() as u32
        })
    }

    /// Get all measurements
    pub fn all(&self) -> &HashMap<String, Vec<std::time::Duration>> {
        &self.measurements
    }
}

impl Default for PerformanceMonitor {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock component for testing
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MockComponent {
    pub id: String,
    pub content: String,
    pub props: HashMap<String, String>,
}

impl MockComponent {
    pub fn new(id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            content: content.into(),
            props: HashMap::new(),
        }
    }

    pub fn with_prop(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.props.insert(key.into(), value.into());
        self
    }

    /// Render as HTML
    pub fn render(&self) -> String {
        let props = self
            .props
            .iter()
            .map(|(k, v)| format!("{}=\"{}\"", k, v))
            .collect::<Vec<_>>()
            .join(" ");

        format!(
            "<div id=\"{}\" {}>{}</div>",
            self.id, props, self.content
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_assert_valid() {
        assert!(HtmlAssert::assert_valid_html("<!DOCTYPE html><html></html>"));
        assert!(HtmlAssert::assert_valid_html("<html><body></body></html>"));
    }

    #[test]
    fn test_html_assert_structure() {
        let html = "<html><head></head><body></body></html>";
        assert!(HtmlAssert::assert_structure(html));
    }

    #[test]
    fn test_state_serializer() {
        #[derive(Serialize, Deserialize, PartialEq, Debug)]
        struct TestState {
            count: i32,
        }

        let state = TestState { count: 42 };
        let json = StateSerializer::serialize(&state);
        let deserialized: TestState = StateSerializer::deserialize(&json);
        assert_eq!(state, deserialized);
    }

    #[test]
    fn test_mock_component_render() {
        let component = MockComponent::new("test", "Hello")
            .with_prop("class", "greeting");

        let html = component.render();
        assert!(html.contains("id=\"test\""));
        assert!(html.contains("class=\"greeting\""));
        assert!(html.contains("Hello"));
    }

    #[test]
    fn test_component_harness() {
        let html = "<div id=\"test\"><span class=\"label\">Hello</span></div>";
        let harness = ComponentTestHarness::new(html.to_string());

        harness
            .assert_element_exists("div")
            .assert_element_exists("span")
            .assert_text("Hello");
    }
}
