//! Error overlay demonstration
//!
//! Shows how the error overlay system works with different error types

use iron_core::hot_reload::{ErrorOverlay};

fn main() {
    println!("=== Iron Framework - Error Overlay Demo ===\n");

    // Example 1: Compilation Error
    println!("1. Compilation Error Example:");
    let rustc_output = r#"
error[E0425]: cannot find value `foo` in this scope
  --> src/app.rs:15:5
   |
15 |     foo
   |     ^^^ not found in this scope

For more information about this error, try `rustc --explain E0425`.
"#;

    if let Some(overlay) = ErrorOverlay::from_rustc_error(rustc_output) {
        println!("Title: {}", overlay.title);
        println!("Message: {}", overlay.message);
        println!("Error Code: {:?}", overlay.error_code);
        println!("Location: {:?}:{:?}:{:?}", overlay.file, overlay.line, overlay.column);
        println!();
    }

    // Example 2: Manual Error Creation
    println!("2. Manual Error Creation:");
    let manual_error = ErrorOverlay::new("Type Error", "Expected String, got i32")
        .with_location("src/main.rs".to_string(), 42, 10)
        .with_code("E0308".to_string())
        .with_snippet(
            r#"40 | fn greet(name: String) {
41 |     println!("Hello, {}", name);
42 |     greet(42);
   |           ^^ expected String, got i32
43 | }
"#
            .to_string(),
        );

    println!("Title: {}", manual_error.title);
    println!("Message: {}", manual_error.message);
    println!();

    // Example 3: Panic with Stack Trace
    println!("3. Panic with Stack Trace:");
    let panic_msg = "thread 'main' panicked at 'index out of bounds'";
    let backtrace = r#"
   at app::process_data (src/app.rs:100:5)
   at app::main (src/main.rs:25:9)
   at core::ops::function::FnOnce::call_once (core/ops/function.rs:250:5)
"#;

    let panic_overlay = ErrorOverlay::from_panic(panic_msg, backtrace);
    println!("Title: {}", panic_overlay.title);
    println!("Stack frames: {}", panic_overlay.stack_trace.len());
    for frame in &panic_overlay.stack_trace {
        println!("  - {}: {:?}", frame.function, frame.file);
    }
    println!();

    // Example 4: Generate HTML
    println!("4. HTML Generation:");
    let error = ErrorOverlay::new("Build Error", "Failed to compile component")
        .with_location("src/components/button.rs".to_string(), 15, 20)
        .with_code("E0277".to_string());

    let html = error.generate_html();
    println!("HTML length: {} bytes", html.len());
    println!("Contains styles: {}", html.contains("<style>"));
    println!("Contains error overlay: {}", html.contains("error-overlay"));
    println!();

    // Example 5: SQLx Error
    println!("5. SQLx Compile-Time Error:");
    let sqlx_error = r#"
error: error returned from database: column "nonexistent" does not exist
  --> src/db/queries.rs:10:5
   |
10 |     sqlx::query!("SELECT nonexistent FROM users")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
"#;

    if let Some(overlay) = ErrorOverlay::from_rustc_error(sqlx_error) {
        println!("Detected SQLx error in: {:?}", overlay.file);
    }

    println!("\n=== Demo Complete ===");
}
