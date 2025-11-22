//! HTML injection middleware for development mode
//!
//! Automatically injects LiveReload client script and error overlays
//! into HTML responses during development.

use axum::{
    body::Body,
    extract::Request,
    http::{header, StatusCode},
    middleware::Next,
    response::Response,
};
use axum::body::to_bytes;

use super::error_overlay::ErrorOverlay;

/// Configuration for HTML injection
#[derive(Debug, Clone)]
pub struct InjectionConfig {
    /// Enable injection (typically only in development)
    pub enabled: bool,
    /// Error overlay to inject (if any)
    pub error_overlay: Option<ErrorOverlay>,
    /// Custom scripts to inject
    pub custom_scripts: Vec<String>,
}

impl InjectionConfig {
    /// Create new injection config
    pub fn new() -> Self {
        Self {
            enabled: true,
            error_overlay: None,
            custom_scripts: Vec::new(),
        }
    }

    /// Enable or disable injection
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Set error overlay
    pub fn with_error(mut self, overlay: ErrorOverlay) -> Self {
        self.error_overlay = Some(overlay);
        self
    }

    /// Add custom script
    pub fn add_script(mut self, script: String) -> Self {
        self.custom_scripts.push(script);
        self
    }
}

impl Default for InjectionConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Injection middleware for Axum
pub async fn injection_middleware(
    config: InjectionConfig,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Skip injection if disabled
    if !config.enabled {
        return Ok(next.run(request).await);
    }

    let response = next.run(request).await;

    // Only inject into HTML responses
    let is_html = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.contains("text/html"))
        .unwrap_or(false);

    if !is_html {
        return Ok(response);
    }

    // Collect response body
    let (parts, body) = response.into_parts();

    let bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    // Convert to string
    let html = match String::from_utf8(bytes.to_vec()) {
        Ok(s) => s,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    // Inject scripts and overlays
    let injected_html = inject_into_html(&html, &config);

    // Calculate content length before creating body
    let content_length = injected_html.len();

    // Rebuild response
    let mut response = Response::from_parts(parts, Body::from(injected_html));

    // Update content-length header
    response.headers_mut().insert(
        header::CONTENT_LENGTH,
        content_length.to_string().parse().unwrap(),
    );

    Ok(response)
}

/// Inject scripts and overlays into HTML
fn inject_into_html(html: &str, config: &InjectionConfig) -> String {
    // If injection is disabled, return HTML unchanged
    if !config.enabled {
        return html.to_string();
    }

    // Find injection point (before </body>)
    let injection_point = html.rfind("</body>").unwrap_or(html.len());

    let mut injections = Vec::new();

    // Add LiveReload client script
    let client_script = include_str!("client.js");
    injections.push(format!(
        r#"<script type="text/javascript">{}</script>"#,
        client_script
    ));

    // Add custom scripts
    for script in &config.custom_scripts {
        injections.push(format!(
            r#"<script type="text/javascript">{}</script>"#,
            script
        ));
    }

    // Add error overlay if present
    if let Some(overlay) = &config.error_overlay {
        injections.push(overlay.generate_html());
    }

    // Inject before </body>
    let injection_html = injections.join("\n");

    format!(
        "{}{}{}",
        &html[..injection_point],
        injection_html,
        &html[injection_point..]
    )
}

/// Create injection middleware layer
pub fn create_injection_middleware(
    config: InjectionConfig,
) -> impl Fn(Request, Next) -> std::pin::Pin<
    Box<dyn std::future::Future<Output = Result<Response, StatusCode>> + Send>,
> + Clone {
    move |req: Request, next: Next| {
        let config = config.clone();
        Box::pin(async move { injection_middleware(config, req, next).await })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inject_into_html() {
        let html = r#"<!DOCTYPE html>
<html>
<head><title>Test</title></head>
<body>
<h1>Hello</h1>
</body>
</html>"#;

        let config = InjectionConfig::new()
            .add_script("console.log('test');".to_string());

        let result = inject_into_html(html, &config);

        assert!(result.contains("<script"));
        assert!(result.contains("console.log('test');"));
        assert!(result.contains("</body>"));

        // Script should be before </body>
        let script_pos = result.find("<script").unwrap();
        let body_close_pos = result.find("</body>").unwrap();
        assert!(script_pos < body_close_pos);
    }

    #[test]
    fn test_inject_with_error_overlay() {
        let html = r#"<html><body><h1>Test</h1></body></html>"#;

        let overlay = ErrorOverlay::new("Test Error", "Something went wrong")
            .with_location("test.rs".to_string(), 10, 5);

        let config = InjectionConfig::new().with_error(overlay);

        let result = inject_into_html(html, &config);

        assert!(result.contains("error-overlay"));
        assert!(result.contains("Test Error"));
        assert!(result.contains("Something went wrong"));
    }

    #[test]
    fn test_inject_no_body_tag() {
        let html = r#"<html><div>No body tag</div></html>"#;
        let config = InjectionConfig::new()
            .add_script("test();".to_string());

        let result = inject_into_html(html, &config);

        // Should append to end if no </body> found
        assert!(result.contains("<script"));
        assert!(result.contains("test();"));
    }

    #[test]
    fn test_config_builder() {
        let config = InjectionConfig::new()
            .enabled(true)
            .add_script("script1".to_string())
            .add_script("script2".to_string());

        assert!(config.enabled);
        assert_eq!(config.custom_scripts.len(), 2);
        assert_eq!(config.custom_scripts[0], "script1");
        assert_eq!(config.custom_scripts[1], "script2");
    }

    #[test]
    fn test_disabled_injection() {
        let html = r#"<html><body><h1>Test</h1></body></html>"#;
        let config = InjectionConfig::new()
            .enabled(false)
            .add_script("should_not_appear".to_string());

        let result = inject_into_html(html, &config);

        // When disabled, HTML should be unchanged
        assert_eq!(result, html);
    }
}
