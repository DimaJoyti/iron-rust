//! LiveReload server demonstration
//!
//! Run with: cargo run --example livereload_demo --features hot-reload
//!
//! This example:
//! 1. Starts a LiveReload WebSocket server on port 3001
//! 2. Watches the src directory for file changes
//! 3. Broadcasts reload messages to connected browsers
//!
//! Open the generated test.html in a browser to see it in action.

use iron_core::hot_reload::{FileWatcherBuilder, LiveReloadServer};
use std::fs;
use std::sync::Arc;
use std::time::Duration;

#[cfg(not(feature = "hot-reload"))]
fn main() {
    eprintln!("This example requires the 'hot-reload' feature.");
    eprintln!("Run with: cargo run --example livereload_demo --features hot-reload");
}

#[cfg(feature = "hot-reload")]

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create test HTML file
    create_test_html()?;

    println!("🔄 Starting LiveReload Demo");
    println!("📝 Open test_livereload.html in your browser");
    println!("✏️  Edit files in the current directory to see auto-reload");
    println!("⏹️  Press Ctrl+C to stop\n");

    // Create LiveReload server
    let livereload: Arc<LiveReloadServer> = Arc::new(LiveReloadServer::default()?);
    let livereload_clone = Arc::clone(&livereload);

    println!("🌐 LiveReload server starting on ws://localhost:3001");

    // Start LiveReload server in background
    let server_handle = tokio::spawn(async move {
        if let Err(e) = livereload_clone.start().await {
            eprintln!("LiveReload server error: {}", e);
        }
    });

    // Give server time to start
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Create file watcher
    println!("👀 Watching current directory for changes...\n");

    let watcher = FileWatcherBuilder::new(".")
        .watch_patterns(&["*.rs", "*.toml", "*.html", "*.css", "*.js"])
        .ignore_patterns(&["target", ".git", "node_modules"])
        .debounce_duration(Duration::from_millis(200))
        .build()?;

    // Watch for file changes and broadcast reload
    let reload_sender = livereload.clone();
    tokio::spawn(async move {
        loop {
            match watcher.recv_timeout(Duration::from_secs(60)) {
                Ok(event) => {
                    let path = event.path().display().to_string();
                    println!("📁 File changed: {}", path);

                    // Broadcast reload to all connected browsers
                    match reload_sender.broadcast_reload("file_changed", Some(path.clone())) {
                        Ok(count) => {
                            if count > 0 {
                                println!("📡 Sent reload to {} client(s)", count);
                            }
                        }
                        Err(e) => {
                            eprintln!("Failed to broadcast: {}", e);
                        }
                    }
                }
                Err(e) => {
                    // Timeout is normal, just continue
                    if !matches!(e, std::sync::mpsc::RecvTimeoutError::Timeout) {
                        eprintln!("Watcher error: {}", e);
                    }
                }
            }
        }
    });

    // Status update task
    let status_server = livereload.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(10));
        loop {
            interval.tick().await;
            let count = status_server.client_count().await;
            if count > 0 {
                println!("💚 {} client(s) connected", count);
            }
        }
    });

    // Wait for server (runs until Ctrl+C)
    server_handle.await?;

    Ok(())
}

fn create_test_html() -> std::io::Result<()> {
    let html = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>LiveReload Demo</title>
    <style>
        body {
            font-family: system-ui, -apple-system, sans-serif;
            max-width: 800px;
            margin: 50px auto;
            padding: 20px;
            background: #f5f5f5;
        }
        .container {
            background: white;
            padding: 30px;
            border-radius: 8px;
            box-shadow: 0 2px 8px rgba(0,0,0,0.1);
        }
        h1 {
            color: #333;
            margin-top: 0;
        }
        .status {
            padding: 15px;
            background: #e8f5e9;
            border-left: 4px solid #4caf50;
            border-radius: 4px;
            margin: 20px 0;
        }
        .instructions {
            background: #fff3cd;
            padding: 15px;
            border-left: 4px solid #ffc107;
            border-radius: 4px;
            margin: 20px 0;
        }
        code {
            background: #f5f5f5;
            padding: 2px 6px;
            border-radius: 3px;
            font-family: 'Monaco', 'Courier New', monospace;
        }
        #reload-count {
            font-weight: bold;
            color: #4caf50;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>🔄 LiveReload Demo</h1>

        <div class="status">
            <strong>Status:</strong> Connected to LiveReload server
            <br>
            <strong>Reloads:</strong> <span id="reload-count">0</span>
        </div>

        <div class="instructions">
            <h3>Try it out:</h3>
            <ol>
                <li>Edit any <code>.rs</code>, <code>.toml</code>, <code>.html</code>, or <code>.css</code> file</li>
                <li>Save the file</li>
                <li>Watch this page reload automatically!</li>
            </ol>
        </div>

        <p>Current time: <strong id="current-time"></strong></p>
        <p>This demonstrates hot reload working correctly. The time updates on each reload.</p>
    </div>

    <script>
    // Update current time
    function updateTime() {
        document.getElementById('current-time').textContent = new Date().toLocaleTimeString();
    }
    updateTime();

    // Track reload count
    let reloadCount = parseInt(localStorage.getItem('reloadCount') || '0');
    document.getElementById('reload-count').textContent = reloadCount;

    // LiveReload client
    (function() {
        const ws = new WebSocket('ws://localhost:3001');

        ws.onopen = () => {
            console.log('🔄 Connected to LiveReload');
        };

        ws.onmessage = (event) => {
            const msg = JSON.parse(event.data);
            if (msg.type === 'reload') {
                console.log('🔄 Reloading:', msg.path);
                reloadCount++;
                localStorage.setItem('reloadCount', reloadCount);
                location.reload();
            } else if (msg.type === 'ping') {
                ws.send(JSON.stringify({ type: 'pong' }));
            }
        };

        ws.onerror = (error) => {
            console.error('LiveReload error:', error);
        };

        ws.onclose = () => {
            console.log('LiveReload disconnected, reconnecting...');
            setTimeout(() => location.reload(), 1000);
        };
    })();
    </script>
</body>
</html>"#;

    fs::write("test_livereload.html", html)?;
    println!("✅ Created test_livereload.html");
    Ok(())
}
