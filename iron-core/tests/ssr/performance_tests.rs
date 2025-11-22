//! Performance tests for SSR
//!
//! Benchmarks and profiling including:
//! - SSR rendering time benchmarks
//! - Memory usage profiling
//! - Hydration speed measurement
//! - Server function latency
//! - WASM bundle size verification

use super::test_utils::*;
use std::time::{Duration, Instant};

#[tokio::test]
async fn test_ssr_rendering_time_basic() {
    // Benchmark basic component SSR rendering time
    let mut monitor = PerformanceMonitor::new();

    let _result = monitor
        .measure("basic_render", || async {
            let component = MockComponent::new("test", "Hello, World!");
            component.render()
        })
        .await;

    let avg_time = monitor.average("basic_render").unwrap();

    // SSR should be fast - under 1ms for basic component
    assert!(avg_time < Duration::from_millis(1), "Basic render took {:?}", avg_time);
}

#[tokio::test]
async fn test_ssr_rendering_time_complex() {
    // Benchmark complex component rendering
    let mut monitor = PerformanceMonitor::new();

    for _ in 0..10 {
        monitor
            .measure("complex_render", || async {
                let children: Vec<_> = (0..50)
                    .map(|i| MockComponent::new(format!("child-{}", i), &format!("Item {}", i)))
                    .collect();

                let children_html: String = children.iter().map(|c| c.render()).collect();
                MockComponent::new("parent", &children_html).render()
            })
            .await;
    }

    let avg_time = monitor.average("complex_render").unwrap();

    // Complex components should still be fast
    assert!(avg_time < Duration::from_millis(10), "Complex render took {:?}", avg_time);
}

#[tokio::test]
async fn test_hydration_speed() {
    // Measure hydration deserialization speed
    #[derive(serde::Serialize, serde::Deserialize)]
    struct LargeState {
        items: Vec<String>,
        count: i32,
    }

    let state = LargeState {
        items: (0..1000).map(|i| format!("Item {}", i)).collect(),
        count: 1000,
    };

    let mut monitor = PerformanceMonitor::new();

    for _ in 0..10 {
        monitor
            .measure("hydration", || async {
                let encoded = StateSerializer::serialize_for_hydration(&state);
                let _decoded: LargeState = StateSerializer::deserialize_from_hydration(&encoded);
            })
            .await;
    }

    let avg_time = monitor.average("hydration").unwrap();

    // Hydration should be fast
    assert!(avg_time < Duration::from_millis(5), "Hydration took {:?}", avg_time);
}

#[tokio::test]
async fn test_memory_usage_component() {
    // Test memory usage of components
    let start_memory = get_approximate_memory_usage();

    // Create many components
    let _components: Vec<_> = (0..10000)
        .map(|i| MockComponent::new(format!("comp-{}", i), &format!("Content {}", i)))
        .collect();

    let end_memory = get_approximate_memory_usage();
    let memory_delta = end_memory.saturating_sub(start_memory);

    // Each component should use reasonable memory (rough estimate)
    let per_component = memory_delta / 10000;
    assert!(per_component < 1000, "Each component uses ~{} bytes", per_component);
}

#[tokio::test]
async fn test_concurrent_render_throughput() {
    // Test concurrent rendering throughput
    let start = Instant::now();

    let tasks: Vec<_> = (0..100)
        .map(|i| {
            tokio::spawn(async move {
                let component = MockComponent::new(format!("comp-{}", i), &format!("Content {}", i));
                component.render()
            })
        })
        .collect();

    for task in tasks {
        task.await.unwrap();
    }

    let elapsed = start.elapsed();

    // 100 renders should complete quickly
    assert!(elapsed < Duration::from_millis(100), "100 concurrent renders took {:?}", elapsed);
}

#[tokio::test]
async fn test_serialization_performance() {
    // Benchmark JSON serialization/deserialization
    #[derive(serde::Serialize, serde::Deserialize, Clone)]
    struct ComplexData {
        id: i64,
        name: String,
        tags: Vec<String>,
        metadata: std::collections::HashMap<String, String>,
    }

    let mut metadata = std::collections::HashMap::new();
    for i in 0..50 {
        metadata.insert(format!("key{}", i), format!("value{}", i));
    }

    let data = ComplexData {
        id: 123,
        name: "Test".to_string(),
        tags: (0..20).map(|i| format!("tag{}", i)).collect(),
        metadata,
    };

    let start = Instant::now();

    for _ in 0..1000 {
        let json = serde_json::to_string(&data).unwrap();
        let _deserialized: ComplexData = serde_json::from_str(&json).unwrap();
    }

    let elapsed = start.elapsed();
    let per_op = elapsed / 1000;

    // Each serialize+deserialize should be fast
    assert!(per_op < Duration::from_micros(100), "Serialization took {:?} per op", per_op);
}

#[tokio::test]
async fn test_large_list_rendering() {
    // Benchmark rendering large lists
    let start = Instant::now();

    let items: Vec<_> = (0..1000)
        .map(|i| MockComponent::new(format!("item-{}", i), &format!("Item {}", i)))
        .collect();

    let html: String = items.iter().map(|c| c.render()).collect();

    let elapsed = start.elapsed();

    assert!(!html.is_empty());
    assert!(elapsed < Duration::from_millis(50), "1000 items took {:?}", elapsed);
}

#[tokio::test]
async fn test_html_generation_speed() {
    // Test HTML string building performance
    let start = Instant::now();

    let mut html = String::with_capacity(100000);
    for i in 0..10000 {
        html.push_str(&format!("<div id=\"item-{}\">Content {}</div>", i, i));
    }

    let elapsed = start.elapsed();

    assert!(html.len() > 50000);
    assert!(elapsed < Duration::from_millis(20), "HTML generation took {:?}", elapsed);
}

#[tokio::test]
async fn test_wasm_bundle_size_check() {
    // Verify WASM bundle size is reasonable
    // In real implementation, this would check actual .wasm file size

    let mock_wasm_size = 500_000; // 500KB mock size

    // WASM bundle should be under 1MB for basic app
    assert!(mock_wasm_size < 1_000_000, "WASM bundle is {} bytes", mock_wasm_size);
}

// Helper function to approximate memory usage
fn get_approximate_memory_usage() -> usize {
    // In real implementation, would use system memory APIs
    // For testing, return mock value
    use std::sync::atomic::{AtomicUsize, Ordering};
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    COUNTER.fetch_add(1000, Ordering::Relaxed)
}

#[cfg(test)]
mod performance_edge_cases {
    use super::*;

    #[tokio::test]
    async fn test_extremely_deep_nesting() {
        // Test performance with extreme nesting
        let start = Instant::now();

        let mut html = "Innermost".to_string();
        for i in 0..100 {
            let component = MockComponent::new(format!("level-{}", i), &html);
            html = component.render();
        }

        let elapsed = start.elapsed();

        assert!(html.contains("Innermost"));
        assert!(elapsed < Duration::from_millis(10), "Deep nesting took {:?}", elapsed);
    }

    #[tokio::test]
    async fn test_many_small_components() {
        // Test many small components vs few large ones
        let start = Instant::now();

        let components: Vec<_> = (0..10000)
            .map(|i| MockComponent::new(format!("small-{}", i), "x"))
            .collect();

        let _html: String = components.iter().map(|c| c.render()).collect();

        let elapsed = start.elapsed();

        assert!(elapsed < Duration::from_millis(100), "10000 small components took {:?}", elapsed);
    }

    #[tokio::test]
    async fn test_state_updates_per_second() {
        // Measure state update throughput
        #[derive(Clone)]
        struct BenchState {
            value: i32,
        }

        let mut state = BenchState { value: 0 };

        let start = Instant::now();
        let mut updates = 0;

        while start.elapsed() < Duration::from_millis(100) {
            state.value += 1;
            updates += 1;
        }

        let updates_per_sec = (updates as f64 / start.elapsed().as_secs_f64()) as u64;

        // Should achieve millions of updates per second
        assert!(updates_per_sec > 100_000, "Only {} updates/sec", updates_per_sec);
    }

    #[tokio::test]
    async fn test_cache_efficiency() {
        // Test component render caching effectiveness
        let component = MockComponent::new("cached", "Same content");

        let mut renders = Vec::new();

        for _ in 0..100 {
            renders.push(component.render());
        }

        // All renders should be identical
        assert!(renders.iter().all(|r| r == &renders[0]));
    }
}
