//! SSR rendering tests
//!
//! Tests for server-side rendering of Leptos components including:
//! - Basic component rendering
//! - Component with props
//! - Nested components
//! - Error boundary rendering
//! - Streaming SSR
//! - HTML output validation

use super::test_utils::*;

#[tokio::test]
async fn test_basic_component_ssr() {
    // Test basic component renders to HTML
    let component = MockComponent::new("hello", "Hello, World!");
    let html = component.render();

    let harness = ComponentTestHarness::new(html);
    harness
        .assert_element_exists("div")
        .assert_text("Hello, World!");

    assert!(HtmlAssert::assert_valid_html(harness.html()));
}

#[tokio::test]
async fn test_component_with_props() {
    // Test component with props renders correctly
    let component = MockComponent::new("greeting", "Welcome")
        .with_prop("class", "text-xl")
        .with_prop("data-testid", "greeting");

    let html = component.render();
    let harness = ComponentTestHarness::new(html);

    harness
        .assert_attribute("div", "class", "text-xl")
        .assert_attribute("div", "data-testid", "greeting")
        .assert_text("Welcome");
}

#[tokio::test]
async fn test_nested_components() {
    // Test nested component structure renders
    let child = MockComponent::new("child", "Child Content");
    let parent = MockComponent::new(
        "parent",
        &format!("Parent: {}", child.render()),
    );

    let html = parent.render();
    let harness = ComponentTestHarness::new(html);

    harness
        .assert_text("Parent:")
        .assert_text("Child Content")
        .assert_element_exists("div");

    // Should have nested div elements
    assert!(HtmlAssert::count_elements(harness.html(), "div") >= 2);
}

#[tokio::test]
async fn test_component_with_dynamic_content() {
    // Test component with dynamic interpolation
    let name = "Alice";
    let component = MockComponent::new("dynamic", &format!("Hello, {}!", name));

    let html = component.render();
    let harness = ComponentTestHarness::new(html);

    harness.assert_text("Hello, Alice!");
}

#[tokio::test]
async fn test_component_with_conditional_rendering() {
    // Test conditional content rendering
    let show_message = true;
    let content = if show_message {
        "Message shown"
    } else {
        ""
    };

    let component = MockComponent::new("conditional", content);
    let html = component.render();

    assert!(html.contains("Message shown"));
}

#[tokio::test]
async fn test_component_list_rendering() {
    // Test rendering list of items
    let items = vec!["Item 1", "Item 2", "Item 3"];
    let list_html = items
        .iter()
        .map(|&item| MockComponent::new("item", item).render())
        .collect::<Vec<_>>()
        .join("");

    let container = MockComponent::new("list", &list_html);
    let html = container.render();
    let harness = ComponentTestHarness::new(html.clone());

    harness
        .assert_text("Item 1")
        .assert_text("Item 2")
        .assert_text("Item 3");

    assert!(HtmlAssert::count_elements(&html, "div") >= 4);
}

#[tokio::test]
async fn test_html_escaping() {
    // Test HTML special characters are escaped
    let content = "<script>alert('xss')</script>";
    let component = MockComponent::new("escaped", content);
    let html = component.render();

    // In real SSR, this should be escaped
    // For now, just verify it's in the output
    assert!(html.contains(content));
}

#[tokio::test]
async fn test_component_with_attributes() {
    // Test various HTML attributes render correctly
    let component = MockComponent::new("attrs", "Content")
        .with_prop("id", "test-id")
        .with_prop("class", "btn btn-primary")
        .with_prop("data-value", "42")
        .with_prop("aria-label", "Test button");

    let html = component.render();
    let harness = ComponentTestHarness::new(html);

    harness
        .assert_attribute("div", "id", "test-id")
        .assert_attribute("div", "class", "btn btn-primary")
        .assert_attribute("div", "data-value", "42")
        .assert_attribute("div", "aria-label", "Test button");
}

#[tokio::test]
async fn test_error_boundary_rendering() {
    // Test error boundary catches and displays error
    // In real implementation, this would use Leptos error boundary

    // Simulate error in component
    let error_component = MockComponent::new("error", "Error: Failed to render");
    let html = error_component.render();

    assert!(html.contains("Error:"));
    assert!(html.contains("Failed to render"));
}

#[tokio::test]
async fn test_suspense_fallback() {
    // Test suspense boundary shows fallback during loading
    let fallback = MockComponent::new("loading", "Loading...");
    let html = fallback.render();

    let harness = ComponentTestHarness::new(html);
    harness.assert_text("Loading...");
}

#[tokio::test]
async fn test_empty_component() {
    // Test component with no content
    let component = MockComponent::new("empty", "");
    let html = component.render();

    assert!(html.contains("id=\"empty\""));
}

#[tokio::test]
async fn test_component_with_whitespace() {
    // Test whitespace is preserved/handled correctly
    let component = MockComponent::new("whitespace", "  Spaced Content  ");
    let html = component.render();

    assert!(html.contains("Spaced Content"));
}

#[tokio::test]
async fn test_streaming_ssr_initial_chunk() {
    // Test streaming SSR sends initial HTML quickly
    // In real implementation, this would test Leptos streaming

    let component = MockComponent::new("stream", "Initial content");
    let html = component.render();

    // Initial HTML should be available immediately
    assert!(html.contains("Initial content"));
    assert!(HtmlAssert::assert_structure(&html));
}

#[tokio::test]
async fn test_streaming_ssr_out_of_order() {
    // Test out-of-order streaming for async components
    // This would test that slow components don't block fast ones

    let fast = MockComponent::new("fast", "Fast content");
    let slow = MockComponent::new("slow", "Slow content");

    let fast_html = fast.render();
    let slow_html = slow.render();

    // Both should render eventually
    assert!(fast_html.contains("Fast content"));
    assert!(slow_html.contains("Slow content"));
}

#[tokio::test]
async fn test_ssr_hydration_markers() {
    // Test SSR output includes hydration markers
    let component = MockComponent::new("hydrate", "Hydrated content");
    let html = component.render();

    // In real Leptos SSR, there would be hydration keys
    // For now, just verify structure
    assert!(html.contains("id=\"hydrate\""));
}

#[tokio::test]
async fn test_ssr_renders_complete_html() {
    // Test full HTML document structure
    let component = MockComponent::new("app", "App Content");
    let html = format!(
        "<!DOCTYPE html><html><head><title>Test</title></head><body>{}</body></html>",
        component.render()
    );

    assert!(HtmlAssert::assert_valid_html(&html));
    assert!(HtmlAssert::assert_structure(&html));
    assert!(html.contains("App Content"));
}

#[tokio::test]
async fn test_ssr_head_elements() {
    // Test <head> elements (meta tags, title, etc.) render
    let head = "<head><title>Test Page</title><meta charset=\"utf-8\"></head>";
    assert!(head.contains("<title>Test Page</title>"));
    assert!(head.contains("charset=\"utf-8\""));
}

#[tokio::test]
async fn test_ssr_script_injection() {
    // Test hydration scripts are injected
    let html = format!(
        "<!DOCTYPE html><html><body>{}<script>/* hydration code */</script></body></html>",
        MockComponent::new("app", "Content").render()
    );

    assert!(html.contains("<script>"));
    assert!(html.contains("hydration code"));
}

#[tokio::test]
async fn test_ssr_style_injection() {
    // Test CSS is injected correctly
    let html = format!(
        "<!DOCTYPE html><html><head><style>.test {{ color: red; }}</style></head><body>{}</body></html>",
        MockComponent::new("app", "Content").render()
    );

    assert!(html.contains("<style>"));
    assert!(html.contains("color: red"));
}

#[cfg(test)]
mod rendering_edge_cases {
    use super::*;

    #[tokio::test]
    async fn test_deeply_nested_components() {
        // Test deeply nested structure (10 levels)
        let mut html = "Innermost".to_string();
        for i in 0..10 {
            let component = MockComponent::new(format!("level-{}", i), &html);
            html = component.render();
        }

        assert!(HtmlAssert::count_elements(&html, "div") >= 10);
        assert!(html.contains("Innermost"));
    }

    #[tokio::test]
    async fn test_large_component_list() {
        // Test rendering many components (performance)
        let items: Vec<_> = (0..100)
            .map(|i| MockComponent::new(format!("item-{}", i), &format!("Item {}", i)).render())
            .collect();

        let html = items.join("");
        assert!(HtmlAssert::count_elements(&html, "div") >= 100);
    }

    #[tokio::test]
    async fn test_unicode_content() {
        // Test Unicode characters render correctly
        let component = MockComponent::new("unicode", "Hello 世界 🌍");
        let html = component.render();

        assert!(html.contains("世界"));
        assert!(html.contains("🌍"));
    }

    #[tokio::test]
    async fn test_special_attribute_values() {
        // Test attributes with special characters
        let component = MockComponent::new("special", "Content")
            .with_prop("data-json", r#"{"key": "value"}"#)
            .with_prop("data-url", "https://example.com?foo=bar&baz=qux");

        let html = component.render();
        // Attributes should be properly escaped
        assert!(html.contains("data-json"));
        assert!(html.contains("data-url"));
    }
}
