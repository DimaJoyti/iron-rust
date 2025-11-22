//! Development server with hot reload

use anyhow::{Context, Result};
use console::style;
use indicatif::{ProgressBar, ProgressStyle};
use iron_core::hot_reload::LiveReloadServer;
use notify::{RecursiveMode, Watcher};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio::time::sleep;

/// File change event
#[derive(Debug, Clone)]
enum ChangeEvent {
    Backend,   // .rs files in src/
    Frontend,  // .rs files in frontend/
    Assets,    // static assets
    Config,    // Cargo.toml, iron.toml
}

/// Development server state
struct DevServer {
    port: u16,
    release: bool,
    wasm_opt: bool,
    #[allow(dead_code)]
    auto_open: bool,
    server_process: Arc<Mutex<Option<Child>>>,
    last_build: Arc<Mutex<Instant>>,
    livereload_server: Option<Arc<LiveReloadServer>>,
}

impl DevServer {
    fn new(port: u16, release: bool, wasm_opt: bool, auto_open: bool) -> Self {
        // Create LiveReload server
        let livereload_server = LiveReloadServer::default()
            .ok()
            .map(Arc::new);

        if livereload_server.is_some() {
            println!("   {} {}",
                style("🔄 LiveReload").green(),
                style("enabled on ws://localhost:3001").dim()
            );
        }

        Self {
            port,
            release,
            wasm_opt,
            auto_open,
            server_process: Arc::new(Mutex::new(None)),
            last_build: Arc::new(Mutex::new(Instant::now())),
            livereload_server,
        }
    }

    /// Kill the running server process
    fn kill_server(&self) -> Result<()> {
        let mut process = self.server_process.lock().unwrap();
        if let Some(mut child) = process.take() {
            #[cfg(unix)]
            {
                use std::process::Command as StdCommand;
                let _ = StdCommand::new("kill")
                    .arg("-TERM")
                    .arg(child.id().to_string())
                    .output();
            }
            #[cfg(not(unix))]
            {
                let _ = child.kill();
            }
            let _ = child.wait();
        }
        Ok(())
    }

    /// Start the server process
    fn start_server(&self) -> Result<()> {
        self.kill_server()?;

        let mut cmd = Command::new("cargo");
        cmd.arg("run")
            .arg("--bin")
            .arg("iron-app")
            .env("IRON_PORT", self.port.to_string())
            .env("IRON_ENV", "development")
            .env("CARGO_INCREMENTAL", "1")
            .env("RUST_LOG", "info")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if self.release {
            cmd.arg("--release");
        }

        let child = cmd.spawn().context("Failed to start server")?;
        *self.server_process.lock().unwrap() = Some(child);

        Ok(())
    }

    /// Run initial build
    async fn initial_build(&self) -> Result<()> {
        println!("\n{}", style("🦀 Iron Development Server").cyan().bold());
        println!();

        let pb = create_spinner("Building backend...");
        let start = Instant::now();

        // Build backend
        self.build_backend().await?;
        pb.finish_with_message(format!(
            "✓ Backend compiled in {:.1}s",
            start.elapsed().as_secs_f32()
        ));

        // Build frontend
        let pb = create_spinner("Building frontend...");
        let start = Instant::now();
        self.build_frontend().await?;
        pb.finish_with_message(format!(
            "✓ Frontend compiled in {:.1}s",
            start.elapsed().as_secs_f32()
        ));

        *self.last_build.lock().unwrap() = Instant::now();
        Ok(())
    }

    /// Build backend
    async fn build_backend(&self) -> Result<()> {
        let mut cmd = Command::new("cargo");
        cmd.arg("build")
            .arg("--bin")
            .arg("iron-app")
            .env("CARGO_INCREMENTAL", "1");

        if self.release {
            cmd.arg("--release");
        }

        let output = cmd.output().context("Failed to build backend")?;
        if !output.status.success() {
            anyhow::bail!(
                "Backend build failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(())
    }

    /// Build frontend
    async fn build_frontend(&self) -> Result<()> {
        let mut cmd = Command::new("cargo");
        cmd.arg("leptos")
            .arg("build")
            .env("CARGO_INCREMENTAL", "1");

        if self.release {
            cmd.arg("--release");
        }

        if self.wasm_opt {
            cmd.arg("--wasm-opt");
        }

        let output = cmd.output().context("Failed to build frontend")?;
        if !output.status.success() {
            anyhow::bail!(
                "Frontend build failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(())
    }

    /// Handle file change
    async fn handle_change(&self, event: ChangeEvent) -> Result<()> {
        // Debounce: ignore changes within 500ms
        {
            let last = self.last_build.lock().unwrap();
            if last.elapsed() < Duration::from_millis(500) {
                return Ok(());
            }
        }

        let start = Instant::now();
        let timestamp = chrono::Local::now().format("%H:%M:%S");

        match event {
            ChangeEvent::Backend => {
                println!(
                    "\n[{}] {} {}",
                    style(timestamp).dim(),
                    style("Backend changed").yellow(),
                    style("→ rebuilding...").dim()
                );

                self.build_backend().await?;
                self.start_server()?;

                println!(
                    "   {} Rebuilt in {:.1}s",
                    style("⚡").green(),
                    start.elapsed().as_secs_f32()
                );

                // Broadcast reload to connected browsers
                if let Some(lr) = &self.livereload_server {
                    let count = lr.broadcast_reload("backend_changed", Some("backend".to_string()))?;
                    if count > 0 {
                        println!("   {} Reloaded {} browser(s)", style("🔄").cyan(), count);
                    }
                }
            }
            ChangeEvent::Frontend => {
                println!(
                    "\n[{}] {} {}",
                    style(timestamp).dim(),
                    style("Frontend changed").yellow(),
                    style("→ rebuilding...").dim()
                );

                self.build_frontend().await?;

                println!(
                    "   {} Rebuilt in {:.1}s",
                    style("⚡").green(),
                    start.elapsed().as_secs_f32()
                );

                // Broadcast reload to connected browsers
                if let Some(lr) = &self.livereload_server {
                    let count = lr.broadcast_reload("frontend_changed", Some("frontend".to_string()))?;
                    if count > 0 {
                        println!("   {} Reloaded {} browser(s)", style("🔄").cyan(), count);
                    }
                }
            }
            ChangeEvent::Assets => {
                println!(
                    "\n[{}] {} {}",
                    style(timestamp).dim(),
                    style("Assets changed").yellow(),
                    style("→ copying...").dim()
                );

                self.copy_assets()?;

                println!("   {} Updated", style("✓").green());

                // Broadcast reload to connected browsers
                if let Some(lr) = &self.livereload_server {
                    let count = lr.broadcast_reload("assets_changed", Some("assets".to_string()))?;
                    if count > 0 {
                        println!("   {} Reloaded {} browser(s)", style("🔄").cyan(), count);
                    }
                }
            }
            ChangeEvent::Config => {
                println!(
                    "\n[{}] {} {}",
                    style(timestamp).dim(),
                    style("Config changed").yellow(),
                    style("→ rebuilding...").dim()
                );

                self.build_backend().await?;
                self.build_frontend().await?;
                self.start_server()?;

                println!(
                    "   {} Rebuilt in {:.1}s",
                    style("⚡").green(),
                    start.elapsed().as_secs_f32()
                );

                // Broadcast reload to connected browsers
                if let Some(lr) = &self.livereload_server {
                    let count = lr.broadcast_reload("config_changed", Some("config".to_string()))?;
                    if count > 0 {
                        println!("   {} Reloaded {} browser(s)", style("🔄").cyan(), count);
                    }
                }
            }
        }

        *self.last_build.lock().unwrap() = Instant::now();
        Ok(())
    }

    /// Copy static assets to dist
    fn copy_assets(&self) -> Result<()> {
        if Path::new("static").exists() {
            fs_extra::dir::copy(
                "static",
                "dist",
                &fs_extra::dir::CopyOptions::new().overwrite(true),
            )
            .context("Failed to copy assets")?;
        }
        Ok(())
    }
}

impl Drop for DevServer {
    fn drop(&mut self) {
        let _ = self.kill_server();
    }
}

/// Create a spinner progress bar
fn create_spinner(msg: &str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.cyan} {msg}")
            .unwrap(),
    );
    pb.set_message(msg.to_string());
    pb.enable_steady_tick(Duration::from_millis(80));
    pb
}

/// Determine change type from path
fn classify_change(path: &Path) -> Option<ChangeEvent> {
    let path_str = path.to_string_lossy();

    if path_str.ends_with(".rs") {
        if path_str.contains("frontend/") || path_str.contains("src/app/") {
            Some(ChangeEvent::Frontend)
        } else if path_str.contains("src/") {
            Some(ChangeEvent::Backend)
        } else {
            None
        }
    } else if path_str.ends_with("Cargo.toml") || path_str.ends_with("iron.toml") {
        Some(ChangeEvent::Config)
    } else if path_str.starts_with("static/") {
        Some(ChangeEvent::Assets)
    } else {
        None
    }
}

/// Start development server
#[allow(dead_code)]
pub async fn start_dev_server(port: u16) -> Result<()> {
    start_dev_server_with_options(port, false, false, true).await
}

/// Start development server with options
pub async fn start_dev_server_with_options(
    port: u16,
    release: bool,
    wasm_opt: bool,
    auto_open: bool,
) -> Result<()> {
    // Check if we're in an Iron project
    if !Path::new("Cargo.toml").exists() {
        anyhow::bail!("Not in an Iron project directory. Run `iron new` first.");
    }

    // Create dev server
    let server = Arc::new(DevServer::new(port, release, wasm_opt, auto_open));

    // Start LiveReload server if available
    if let Some(ref lr_server) = server.livereload_server {
        let lr_clone = Arc::clone(lr_server);
        tokio::spawn(async move {
            if let Err(e) = lr_clone.start().await {
                eprintln!("LiveReload server error: {}", e);
            }
        });
        // Give LiveReload server time to start
        sleep(Duration::from_millis(500)).await;
    }

    // Initial build
    server.initial_build().await?;

    // Start server
    server.start_server()?;

    // Wait for server to start
    sleep(Duration::from_secs(2)).await;

    // Display ready message
    println!();
    println!("   {} {}", style("🚀 Ready at").green(), style(format!("http://localhost:{}", port)).cyan().underlined());
    println!("   {} {}", style("🔄 Watching for changes...").dim(), style("(Press Ctrl+C to stop)").dim());
    println!();

    // Open browser
    if auto_open {
        let url = format!("http://localhost:{}", port);
        #[cfg(target_os = "macos")]
        let _ = Command::new("open").arg(&url).spawn();
        #[cfg(target_os = "linux")]
        let _ = Command::new("xdg-open").arg(&url).spawn();
        #[cfg(target_os = "windows")]
        let _ = Command::new("cmd").args(&["/C", "start", &url]).spawn();
    }

    // Set up file watcher
    let (tx, mut rx) = mpsc::channel(100);

    let mut watcher = notify::recommended_watcher(move |res: Result<notify::Event, notify::Error>| {
        if let Ok(event) = res {
            for path in event.paths {
                if let Some(change) = classify_change(&path) {
                    let _ = tx.blocking_send(change);
                }
            }
        }
    })?;

    // Watch directories
    let watch_dirs = vec!["src", "frontend", "static", "."];
    for dir in watch_dirs {
        if Path::new(dir).exists() {
            watcher.watch(Path::new(dir), RecursiveMode::Recursive)?;
        }
    }

    // Handle Ctrl+C
    let server_clone = Arc::clone(&server);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.unwrap();
        println!("\n\n{}", style("🛑 Shutting down...").yellow());
        let _ = server_clone.kill_server();
        std::process::exit(0);
    });

    // Watch for changes
    loop {
        if let Some(event) = rx.recv().await {
            if let Err(e) = server.handle_change(event).await {
                eprintln!("{} {}", style("✗ Build failed:").red(), e);

                // Print error with file:line if available
                if let Some(backtrace) = e.source() {
                    eprintln!("{}", style(backtrace).dim());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_change() {
        assert!(matches!(
            classify_change(Path::new("src/main.rs")),
            Some(ChangeEvent::Backend)
        ));
        assert!(matches!(
            classify_change(Path::new("frontend/app.rs")),
            Some(ChangeEvent::Frontend)
        ));
        assert!(matches!(
            classify_change(Path::new("static/style.css")),
            Some(ChangeEvent::Assets)
        ));
        assert!(matches!(
            classify_change(Path::new("Cargo.toml")),
            Some(ChangeEvent::Config)
        ));
        assert!(classify_change(Path::new("README.md")).is_none());
    }
}
