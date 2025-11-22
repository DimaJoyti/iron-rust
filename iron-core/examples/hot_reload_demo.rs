//! Hot reload demonstration
//!
//! This example demonstrates the file watching system for hot reload.
//! Run with: cargo run --example hot_reload_demo

use iron_core::hot_reload::FileWatcherBuilder;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting file watcher on ./src directory...");
    println!("Watching for changes to *.rs, *.toml, *.css, *.js files");
    println!("Press Ctrl+C to stop\n");

    // Create watcher with default patterns
    let watcher = FileWatcherBuilder::new("./src")
        .watch_patterns(&["*.rs", "*.toml", "*.css", "*.js", "*.html"])
        .ignore_patterns(&["target", ".git", "node_modules"])
        .debounce_duration(Duration::from_millis(200))
        .build()?;

    // Process events
    let mut event_count = 0;
    for event in watcher.events() {
        event_count += 1;

        match event {
            e if e.is_modified() => {
                println!("🔄 [{}] Modified: {}", event_count, e.path().display());
            }
            e if e.is_created() => {
                println!("✨ [{}] Created: {}", event_count, e.path().display());
            }
            e if e.is_deleted() => {
                println!("🗑️  [{}] Deleted: {}", event_count, e.path().display());
            }
            e if e.is_renamed() => {
                println!("📝 [{}] Renamed: {}", event_count, e.path().display());
            }
            _ => {
                println!("❓ [{}] Unknown event: {}", event_count, event.path().display());
            }
        }

        // In a real hot reload system, you would trigger a rebuild here
        println!("   → Would trigger rebuild at this point\n");
    }

    Ok(())
}
