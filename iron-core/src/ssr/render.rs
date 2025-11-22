//! Server-side rendering utilities
//!
//! Provides rendering functions for Leptos components:
//! - render_to_string: Complete SSR rendering
//! - render_to_stream: Streaming SSR
//! - Error boundary handling
//! - Hydration script injection

use leptos::*;
use std::fmt::Write as FmtWrite;

/// Render result containing HTML and metadata
pub struct RenderResult {
    /// Rendered HTML content
    pub html: String,

    /// HTTP status code
    pub status: u16,

    /// Additional headers
    pub headers: Vec<(String, String)>,
}

impl RenderResult {
    /// Create successful render result
    pub fn ok(html: String) -> Self {
        Self {
            html,
            status: 200,
            headers: Vec::new(),
        }
    }

    /// Create error render result
    pub fn error(html: String, status: u16) -> Self {
        Self {
            html,
            status,
            headers: Vec::new(),
        }
    }

    /// Add header to result
    pub fn with_header(mut self, name: String, value: String) -> Self {
        self.headers.push((name, value));
        self
    }
}

/// Render Leptos component to complete HTML string
///
/// # Example
/// ```rust,ignore
/// let html = render_to_string(
///     leptos_options,
///     || view! { <App /> },
///     "/",
/// ).await?;
/// ```
pub async fn render_to_string<F, IV>(
    options: LeptosOptions,
    app_fn: F,
    url: &str,
) -> Result<RenderResult, Box<dyn std::error::Error>>
where
    F: Fn() -> IV + Clone + Send + 'static,
    IV: IntoView,
{
    // Create runtime for SSR
    let runtime = create_runtime();

    // Render component with router context
    let html = leptos::leptos_dom::ssr::render_to_string(move || {
        // Render the app
        let app = app_fn();
        app.into_view()
    });

    // Wrap in document template
    let full_html = render_document(&options, &html, url);

    runtime.dispose();

    Ok(RenderResult::ok(full_html))
}

/// Render Leptos component with streaming SSR
///
/// Useful for large pages or slow data fetching
pub async fn render_to_stream<F, IV>(
    options: LeptosOptions,
    app_fn: F,
    url: &str,
) -> Result<RenderResult, Box<dyn std::error::Error>>
where
    F: Fn() -> IV + Clone + Send + 'static,
    IV: IntoView,
{
    // For now, delegate to render_to_string
    // Streaming support requires additional leptos_axum integration
    render_to_string(options, app_fn, url).await
}

/// Render complete HTML document with hydration
fn render_document(options: &LeptosOptions, body: &str, url: &str) -> String {
    let mut html = String::with_capacity(body.len() + 1024);

    // HTML document structure
    write!(
        html,
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Iron App</title>
    <link rel="stylesheet" href="/pkg/style.css" />
</head>
<body>
    <div id="app">{}</div>
    {}{}
</body>
</html>"#,
        body,
        render_hydration_script(options, url),
        render_livereload_script()
    )
    .expect("write to string");

    html
}

/// Generate hydration script for client-side initialization
fn render_hydration_script(options: &LeptosOptions, _url: &str) -> String {
    let pkg_path = &options.site_pkg_dir;
    let output_name = &options.output_name;

    format!(
        r#"<script type="module">
        import init, {{ hydrate }} from '/{pkg_path}/{output_name}.js';
        init('/{pkg_path}/{output_name}_bg.wasm').then(() => {{
            hydrate();
        }});
    </script>"#,
        pkg_path = pkg_path,
        output_name = output_name
    )
}

/// Generate LiveReload script for development mode
#[cfg(feature = "hot-reload")]
fn render_livereload_script() -> String {
    use crate::hot_reload::LIVERELOAD_SCRIPT;

    format!(
        r#"
    <script type="text/javascript">
    {}
    </script>"#,
        LIVERELOAD_SCRIPT
    )
}

/// No-op LiveReload script for production
#[cfg(not(feature = "hot-reload"))]
fn render_livereload_script() -> String {
    String::new()
}

/// Render error boundary fallback
pub fn render_error(status: u16, message: &str) -> RenderResult {
    let html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Error {}</title>
    <style>
        body {{
            font-family: system-ui, -apple-system, sans-serif;
            display: flex;
            align-items: center;
            justify-content: center;
            height: 100vh;
            margin: 0;
            background: #f5f5f5;
        }}
        .error-container {{
            text-align: center;
            padding: 2rem;
            background: white;
            border-radius: 8px;
            box-shadow: 0 2px 8px rgba(0,0,0,0.1);
        }}
        .error-code {{
            font-size: 4rem;
            font-weight: bold;
            color: #e74c3c;
            margin: 0;
        }}
        .error-message {{
            font-size: 1.25rem;
            color: #666;
            margin: 1rem 0 0 0;
        }}
    </style>
</head>
<body>
    <div class="error-container">
        <h1 class="error-code">{}</h1>
        <p class="error-message">{}</p>
    </div>
</body>
</html>"#,
        status, status, message
    );

    RenderResult::error(html, status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_result() {
        let result = RenderResult::ok("<div>Hello</div>".to_string());
        assert_eq!(result.status, 200);
        assert!(result.html.contains("Hello"));
    }

    #[test]
    fn test_render_error() {
        let result = render_error(404, "Not Found");
        assert_eq!(result.status, 404);
        assert!(result.html.contains("404"));
        assert!(result.html.contains("Not Found"));
    }

    #[test]
    fn test_hydration_script() {
        let options = LeptosOptions::builder()
            .output_name("test-app")
            .site_pkg_dir("pkg")
            .build();

        let script = render_hydration_script(&options, "/");
        assert!(script.contains("pkg/test-app.js"));
        assert!(script.contains("pkg/test-app_bg.wasm"));
        assert!(script.contains("hydrate()"));
    }
}
