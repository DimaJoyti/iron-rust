//! Error overlay generation for development mode
//!
//! Generates beautiful error overlays with syntax highlighting,
//! code context, and stack traces for compilation and runtime errors.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Stack frame in error trace
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackFrame {
    /// Function name
    pub function: String,
    /// File path
    pub file: Option<String>,
    /// Line number
    pub line: Option<u32>,
    /// Column number
    pub column: Option<u32>,
}

impl StackFrame {
    /// Create new stack frame
    pub fn new(function: String) -> Self {
        Self {
            function,
            file: None,
            line: None,
            column: None,
        }
    }

    /// Set file location
    pub fn with_location(mut self, file: String, line: u32, column: u32) -> Self {
        self.file = Some(file);
        self.line = Some(line);
        self.column = Some(column);
        self
    }
}

/// Error overlay information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorOverlay {
    /// Error title (e.g., "Compilation Error")
    pub title: String,
    /// Error message
    pub message: String,
    /// File where error occurred
    pub file: Option<String>,
    /// Line number
    pub line: Option<u32>,
    /// Column number
    pub column: Option<u32>,
    /// Code snippet with context
    pub code_snippet: Option<String>,
    /// Stack trace frames
    pub stack_trace: Vec<StackFrame>,
    /// Error code (e.g., "E0425")
    pub error_code: Option<String>,
}

impl ErrorOverlay {
    /// Create new error overlay
    pub fn new(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            file: None,
            line: None,
            column: None,
            code_snippet: None,
            stack_trace: Vec::new(),
            error_code: None,
        }
    }

    /// Set file location
    pub fn with_location(mut self, file: String, line: u32, column: u32) -> Self {
        self.file = Some(file);
        self.line = Some(line);
        self.column = Some(column);
        self
    }

    /// Set code snippet
    pub fn with_snippet(mut self, snippet: String) -> Self {
        self.code_snippet = Some(snippet);
        self
    }

    /// Add stack frame
    pub fn add_frame(mut self, frame: StackFrame) -> Self {
        self.stack_trace.push(frame);
        self
    }

    /// Set error code
    pub fn with_code(mut self, code: String) -> Self {
        self.error_code = Some(code);
        self
    }

    /// Parse Rust compiler error output
    pub fn from_rustc_error(output: &str) -> Option<Self> {
        let mut overlay = ErrorOverlay::new("Compilation Error", "");
        let mut message_lines = Vec::new();
        let mut in_error = false;

        for line in output.lines() {
            // Match error[EXXXX] pattern
            if let Some(code_start) = line.find("error[E") {
                if let Some(code_end) = line[code_start..].find(']') {
                    let code = &line[code_start + 7..code_start + code_end];
                    overlay.error_code = Some(format!("E{}", code));
                }
                in_error = true;

                // Extract main error message
                if let Some(colon_pos) = line.find("]: ") {
                    message_lines.push(line[colon_pos + 3..].trim().to_string());
                }
            }

            // Match file location: --> path/to/file.rs:line:column
            if line.contains("-->") {
                if let Some(arrow_pos) = line.find("-->") {
                    let location = line[arrow_pos + 3..].trim();
                    if let Some(parts) = parse_location(location) {
                        overlay.file = Some(parts.0);
                        overlay.line = Some(parts.1);
                        overlay.column = Some(parts.2);
                    }
                }
            }

            // Collect error message lines
            if in_error && !line.trim().is_empty() && !line.contains("-->") {
                if !line.starts_with("error[") && !line.starts_with("   |") {
                    message_lines.push(line.trim().to_string());
                }
            }

            // Stop at help or note
            if line.trim().starts_with("help:") || line.trim().starts_with("note:") {
                in_error = false;
            }
        }

        if !message_lines.is_empty() {
            overlay.message = message_lines.join(" ");
            Some(overlay)
        } else {
            None
        }
    }

    /// Parse panic backtrace
    pub fn from_panic(panic_msg: &str, backtrace: &str) -> Self {
        let mut overlay = ErrorOverlay::new("Runtime Panic", panic_msg);

        // Parse backtrace frames
        for line in backtrace.lines() {
            if line.contains("::") {
                if let Some(frame) = parse_backtrace_frame(line) {
                    overlay.stack_trace.push(frame);
                }
            }
        }

        overlay
    }

    /// Generate HTML for error overlay
    pub fn generate_html(&self) -> String {
        let styles = include_str!("styles.css");

        let location = if let (Some(file), Some(line), Some(col)) =
            (&self.file, self.line, self.column) {
            format!(
                r#"<div class="error-location">
                    <span class="error-file">{}</span>
                    <span class="error-position">:{}:{}</span>
                </div>"#,
                escape_html(file),
                line,
                col
            )
        } else {
            String::new()
        };

        let error_code = if let Some(code) = &self.error_code {
            format!(r#"<span class="error-code">[{}]</span>"#, escape_html(code))
        } else {
            String::new()
        };

        let code_snippet = if let Some(snippet) = &self.code_snippet {
            format!(
                r#"<div class="code-block">
                    <pre><code>{}</code></pre>
                </div>"#,
                escape_html(snippet)
            )
        } else {
            String::new()
        };

        let stack_trace = if !self.stack_trace.is_empty() {
            let frames = self.stack_trace.iter()
                .map(|frame| {
                    let location = if let (Some(file), Some(line)) = (&frame.file, frame.line) {
                        format!("{}:{}", file, line)
                    } else {
                        String::new()
                    };

                    format!(
                        r#"<div class="stack-frame">
                            <div class="frame-function">{}</div>
                            <div class="frame-location">{}</div>
                        </div>"#,
                        escape_html(&frame.function),
                        escape_html(&location)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");

            format!(
                r#"<div class="stack-trace">
                    <div class="stack-trace-header">Stack Trace</div>
                    {}
                </div>"#,
                frames
            )
        } else {
            String::new()
        };

        format!(
            r#"
<style>{}</style>
<div id="iron-error-overlay" class="error-overlay">
    <div class="error-overlay-content">
        <div class="error-header">
            <div class="error-title">
                <span class="error-icon">✖</span>
                {}
                {}
            </div>
            <button class="error-close" onclick="document.getElementById('iron-error-overlay').remove()">
                ×
            </button>
        </div>
        {}
        <div class="error-message">{}</div>
        {}
        {}
        <div class="error-actions">
            <button onclick="window.location.reload()" class="action-button action-reload">
                <span class="action-icon">↻</span> Reload Page
            </button>
            <button onclick="navigator.clipboard.writeText(document.querySelector('.error-message').textContent)" class="action-button action-copy">
                <span class="action-icon">📋</span> Copy Error
            </button>
        </div>
    </div>
</div>
"#,
            styles,
            escape_html(&self.title),
            error_code,
            location,
            escape_html(&self.message),
            code_snippet,
            stack_trace
        )
    }
}

/// Parse file location string (path:line:column)
fn parse_location(location: &str) -> Option<(String, u32, u32)> {
    let parts: Vec<&str> = location.split(':').collect();
    if parts.len() >= 3 {
        let file = parts[0].to_string();
        let line = parts[1].parse().ok()?;
        let column = parts[2].parse().ok()?;
        Some((file, line, column))
    } else {
        None
    }
}

/// Parse backtrace frame line
fn parse_backtrace_frame(line: &str) -> Option<StackFrame> {
    // Format: "  at function_name (file:line:col)"
    let trimmed = line.trim();

    if let Some(at_pos) = trimmed.find("at ") {
        let after_at = &trimmed[at_pos + 3..];

        if let Some(paren_start) = after_at.find('(') {
            let function = after_at[..paren_start].trim().to_string();

            if let Some(paren_end) = after_at.find(')') {
                let location = &after_at[paren_start + 1..paren_end];

                if let Some((file, line, col)) = parse_location(location) {
                    return Some(
                        StackFrame::new(function)
                            .with_location(file, line, col)
                    );
                }
            }

            return Some(StackFrame::new(function));
        }
    }

    None
}

/// Escape HTML special characters
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

impl fmt::Display for ErrorOverlay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.title, self.message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_overlay_creation() {
        let overlay = ErrorOverlay::new("Test Error", "Something went wrong")
            .with_location("src/main.rs".to_string(), 10, 5);

        assert_eq!(overlay.title, "Test Error");
        assert_eq!(overlay.message, "Something went wrong");
        assert_eq!(overlay.file, Some("src/main.rs".to_string()));
        assert_eq!(overlay.line, Some(10));
        assert_eq!(overlay.column, Some(5));
    }

    #[test]
    fn test_parse_location() {
        let location = "src/main.rs:42:15";
        let result = parse_location(location);

        assert!(result.is_some());
        let (file, line, col) = result.unwrap();
        assert_eq!(file, "src/main.rs");
        assert_eq!(line, 42);
        assert_eq!(col, 15);
    }

    #[test]
    fn test_html_escaping() {
        let text = r#"<script>alert("XSS")</script>"#;
        let escaped = escape_html(text);

        assert!(!escaped.contains('<'));
        assert!(!escaped.contains('>'));
        assert!(escaped.contains("&lt;"));
        assert!(escaped.contains("&gt;"));
    }

    #[test]
    fn test_rustc_error_parsing() {
        let output = r#"
error[E0425]: cannot find value `foo` in this scope
  --> src/app.rs:15:5
   |
15 |     foo
   |     ^^^ not found in this scope
"#;

        let overlay = ErrorOverlay::from_rustc_error(output);
        assert!(overlay.is_some());

        let overlay = overlay.unwrap();
        assert_eq!(overlay.error_code, Some("E0425".to_string()));
        assert_eq!(overlay.file, Some("src/app.rs".to_string()));
        assert_eq!(overlay.line, Some(15));
        assert_eq!(overlay.column, Some(5));
    }

    #[test]
    fn test_stack_frame() {
        let frame = StackFrame::new("my_function".to_string())
            .with_location("src/lib.rs".to_string(), 100, 20);

        assert_eq!(frame.function, "my_function");
        assert_eq!(frame.file, Some("src/lib.rs".to_string()));
        assert_eq!(frame.line, Some(100));
        assert_eq!(frame.column, Some(20));
    }
}
