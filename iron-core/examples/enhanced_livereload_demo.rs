//! Enhanced LiveReload Demo with Error Overlay
//!
//! Demonstrates the complete development experience with:
//! - WebSocket-based live reload
//! - Error overlay injection
//! - Build status messages
//! - Hot module updates

#![allow(dead_code)]

use axum::{
    body::Body,
    http::StatusCode,
    response::{Html, Response},
    Router,
};

#[cfg(feature = "hot-reload")]
use axum::routing::get;

#[cfg(feature = "hot-reload")]
use std::sync::Arc;
#[cfg(feature = "hot-reload")]
use tokio::time::{sleep, Duration};

#[cfg(feature = "hot-reload")]
use iron_core::hot_reload::{
    create_injection_middleware, ErrorOverlay, InjectionConfig, LiveReloadServer, ReloadMessage,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("🔥 Iron Framework - Enhanced LiveReload Demo");
    println!("============================================\n");

    #[cfg(feature = "hot-reload")]
    {
        // Create LiveReload server
        let livereload = Arc::new(LiveReloadServer::default()?);
        let livereload_clone = Arc::clone(&livereload);

        // Start LiveReload server
        tokio::spawn(async move {
            if let Err(e) = livereload_clone.start().await {
                eprintln!("LiveReload server error: {}", e);
            }
        });

        println!("✅ LiveReload server started on ws://localhost:3001");

        // Build the app with injection middleware
        let app = create_app();

        // Start the web server
        let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
        println!("🌐 Web server running on http://localhost:3000");
        println!("\n📝 Available routes:");
        println!("  - http://localhost:3000/          - Normal page");
        println!("  - http://localhost:3000/error     - Page with error overlay");
        println!("  - http://localhost:3000/trigger   - Trigger reload messages");
        println!("\n💡 Press Ctrl+C to stop\n");

        // Spawn background task to simulate build events
        let livereload_events = Arc::clone(&livereload);
        tokio::spawn(async move {
            sleep(Duration::from_secs(5)).await;
            demo_build_cycle(&livereload_events).await;
        });

        axum::serve(listener, app).await?;
    }

    #[cfg(not(feature = "hot-reload"))]
    {
        println!("❌ Hot reload feature not enabled!");
        println!("Run with: cargo run --example enhanced_livereload_demo --features hot-reload");
    }

    Ok(())
}

fn create_app() -> Router {
    #[cfg(feature = "hot-reload")]
    {
        Router::new()
            .route("/", get(index_handler))
            .route("/error", get(error_handler))
            .route("/trigger", get(trigger_handler))
    }

    #[cfg(not(feature = "hot-reload"))]
    {
        Router::new()
    }
}

#[cfg(feature = "hot-reload")]
async fn index_handler() -> Html<String> {
    let html = r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Iron LiveReload Demo</title>
    <style>
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            max-width: 800px;
            margin: 50px auto;
            padding: 20px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
        }
        .container {
            background: rgba(255, 255, 255, 0.1);
            backdrop-filter: blur(10px);
            border-radius: 20px;
            padding: 40px;
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.3);
        }
        h1 {
            font-size: 48px;
            margin-bottom: 20px;
            text-shadow: 0 2px 10px rgba(0, 0, 0, 0.2);
        }
        p {
            font-size: 18px;
            line-height: 1.6;
            opacity: 0.9;
        }
        .button {
            display: inline-block;
            padding: 12px 30px;
            background: white;
            color: #667eea;
            border-radius: 10px;
            text-decoration: none;
            font-weight: 600;
            margin-top: 20px;
            transition: all 0.3s ease;
        }
        .button:hover {
            transform: translateY(-2px);
            box-shadow: 0 10px 30px rgba(0, 0, 0, 0.2);
        }
        .feature-list {
            list-style: none;
            padding: 0;
            margin: 30px 0;
        }
        .feature-list li {
            padding: 10px 0;
            padding-left: 30px;
            position: relative;
        }
        .feature-list li:before {
            content: "⚡";
            position: absolute;
            left: 0;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>🔥 Iron Framework</h1>
        <p>LiveReload is active! Edit this file and watch it update instantly.</p>

        <ul class="feature-list">
            <li>WebSocket-based hot reload</li>
            <li>Beautiful error overlays</li>
            <li>Build status indicator</li>
            <li>Smooth transitions</li>
            <li>Mobile responsive</li>
        </ul>

        <p>Try modifying this HTML in your editor and save the file.</p>

        <a href="/error" class="button">View Error Demo</a>
        <a href="/trigger" class="button">Trigger Reload</a>
    </div>
</body>
</html>
    "#;

    Html(html.to_string())
}

async fn error_handler() -> Response {
    #[cfg(feature = "hot-reload")]
    {
        use iron_core::hot_reload::{ErrorOverlay, InjectionConfig};

        // Create an error overlay
        let overlay = ErrorOverlay::new("Compilation Error", "cannot find value `foo` in this scope")
            .with_location("src/app.rs".to_string(), 15, 5)
            .with_code("E0425".to_string())
            .with_snippet(
                r#"13 | #[component]
14 | pub fn Home() -> impl IntoView {
15 |     foo
   |     ^^^ not found in this scope
16 | }
"#
                .to_string(),
            );

        let config = InjectionConfig::new().with_error(overlay);

        let base_html = r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Error Demo - Iron Framework</title>
    <style>
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            margin: 0;
            padding: 20px;
            background: #1a1a1a;
            color: white;
        }
        .info {
            max-width: 600px;
            margin: 50px auto;
            padding: 30px;
            background: #2a2a2a;
            border-radius: 12px;
            text-align: center;
        }
        h1 { margin-top: 0; }
        a {
            color: #10b981;
            text-decoration: none;
        }
        a:hover {
            text-decoration: underline;
        }
    </style>
</head>
<body>
    <div class="info">
        <h1>Error Overlay Demo</h1>
        <p>This page simulates a compilation error.</p>
        <p>You should see a beautiful error overlay.</p>
        <p><a href="/">← Back to Home</a></p>
    </div>
</body>
</html>
        "#;

        // In a real app, this would be done by the injection middleware
        // For demo purposes, we'll manually inject
        let client_script = iron_core::hot_reload::CLIENT_SCRIPT;
        let overlay_html = config.error_overlay.as_ref().unwrap().generate_html();

        let injected = base_html.replace(
            "</body>",
            &format!(
                r#"<script>{}</script>
{}
</body>"#,
                client_script, overlay_html
            ),
        );

        Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/html")
            .body(Body::from(injected))
            .unwrap()
    }

    #[cfg(not(feature = "hot-reload"))]
    {
        let html = r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Error Demo - Iron Framework</title>
    <style>
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            margin: 0;
            padding: 20px;
            background: #1a1a1a;
            color: white;
        }
        .info {
            max-width: 600px;
            margin: 50px auto;
            padding: 30px;
            background: #2a2a2a;
            border-radius: 12px;
            text-align: center;
        }
        h1 { margin-top: 0; }
        a {
            color: #10b981;
            text-decoration: none;
        }
        a:hover {
            text-decoration: underline;
        }
    </style>
</head>
<body>
    <div class="info">
        <h1>Error Overlay Not Available</h1>
        <p>Hot reload feature is not enabled.</p>
        <p>Run with: cargo run --example enhanced_livereload_demo --features hot-reload</p>
        <p><a href="/">← Back to Home</a></p>
    </div>
</body>
</html>
        "#;

        Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/html")
            .body(Body::from(html))
            .unwrap()
    }
}

async fn trigger_handler() -> Html<String> {
    Html(
        r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>Reload Triggered</title>
    <style>
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            display: flex;
            align-items: center;
            justify-content: center;
            height: 100vh;
            margin: 0;
            background: #10b981;
            color: white;
            font-size: 24px;
        }
    </style>
</head>
<body>
    <div>
        <h1>✅ Reload Triggered!</h1>
        <p>Check your browser console and watch for the reload...</p>
        <script>
            setTimeout(() => window.location.href = '/', 2000);
        </script>
    </div>
</body>
</html>
    "#
        .to_string(),
    )
}

#[cfg(feature = "hot-reload")]
async fn demo_build_cycle(livereload: &LiveReloadServer) {
    println!("\n🔄 Starting demo build cycle...\n");

    loop {
        sleep(Duration::from_secs(10)).await;

        // Simulate build started
        println!("📦 Build started...");
        let _ = livereload.sender().send(ReloadMessage::Reload {
            reason: "building".to_string(),
            path: Some("src/app.rs".to_string()),
        });

        sleep(Duration::from_secs(2)).await;

        // Randomly succeed or fail
        if rand::random::<bool>() {
            println!("✅ Build success!");
            let _ = livereload.broadcast_reload("build_success", Some("src/app.rs".to_string()));
        } else {
            println!("❌ Build failed!");
            // In real implementation, would send error overlay
        }

        sleep(Duration::from_secs(8)).await;
    }
}
