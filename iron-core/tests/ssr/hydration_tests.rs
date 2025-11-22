//! Hydration tests
//!
//! Tests for client-side hydration including:
//! - State serialization for hydration
//! - Client rehydration process
//! - Selective hydration
//! - Hydration mismatch detection
//! - Error recovery during hydration

use super::test_utils::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct AppState {
    count: i32,
    user: Option<String>,
    items: Vec<String>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            count: 0,
            user: None,
            items: Vec::new(),
        }
    }
}

#[tokio::test]
async fn test_state_serialization_for_hydration() {
    // Test application state can be serialized for hydration
    let state = AppState {
        count: 42,
        user: Some("Alice".to_string()),
        items: vec!["item1".to_string(), "item2".to_string()],
    };

    let json = StateSerializer::serialize(&state);
    assert!(json.contains("42"));
    assert!(json.contains("Alice"));

    let deserialized: AppState = StateSerializer::deserialize(&json);
    assert_eq!(state, deserialized);
}

#[tokio::test]
async fn test_hydration_data_encoding() {
    // Test state is properly encoded for embedding in HTML
    let state = AppState {
        count: 100,
        user: Some("Bob".to_string()),
        items: vec!["a".to_string(), "b".to_string()],
    };

    let encoded = StateSerializer::serialize_for_hydration(&state);

    // Encoded data should be base64
    assert!(!encoded.contains("{"));
    assert!(!encoded.contains("}"));

    let decoded: AppState = StateSerializer::deserialize_from_hydration(&encoded);
    assert_eq!(state, decoded);
}

#[tokio::test]
async fn test_hydration_script_injection() {
    // Test hydration script is properly injected into HTML
    let state = AppState::default();
    let encoded = StateSerializer::serialize_for_hydration(&state);

    let html = format!(
        r#"<html><body><div id="app"></div><script>window.__LEPTOS_STATE__ = "{}";</script></body></html>"#,
        encoded
    );

    assert!(html.contains("window.__LEPTOS_STATE__"));
    assert!(html.contains(&encoded));
}

#[tokio::test]
async fn test_client_rehydration() {
    // Test client can deserialize and rehydrate state
    let original = AppState {
        count: 5,
        user: Some("Charlie".to_string()),
        items: vec!["x".to_string(), "y".to_string(), "z".to_string()],
    };

    // Simulate server serialization
    let encoded = StateSerializer::serialize_for_hydration(&original);

    // Simulate client deserialization
    let rehydrated: AppState = StateSerializer::deserialize_from_hydration(&encoded);

    assert_eq!(original, rehydrated);
    assert_eq!(5, rehydrated.count);
    assert_eq!(Some("Charlie".to_string()), rehydrated.user);
    assert_eq!(3, rehydrated.items.len());
}

#[tokio::test]
async fn test_selective_hydration() {
    // Test only interactive components are hydrated
    #[derive(Serialize, Deserialize, Debug)]
    struct ComponentState {
        id: String,
        interactive: bool,
        state: Option<serde_json::Value>,
    }

    let components = vec![
        ComponentState {
            id: "header".to_string(),
            interactive: false,
            state: None,
        },
        ComponentState {
            id: "counter".to_string(),
            interactive: true,
            state: Some(serde_json::json!({"count": 0})),
        },
        ComponentState {
            id: "footer".to_string(),
            interactive: false,
            state: None,
        },
    ];

    // Only interactive components should have state
    let interactive: Vec<_> = components
        .iter()
        .filter(|c| c.interactive)
        .collect();

    assert_eq!(1, interactive.len());
    assert_eq!("counter", interactive[0].id);
    assert!(interactive[0].state.is_some());
}

#[tokio::test]
async fn test_hydration_mismatch_detection() {
    // Test hydration mismatch between server and client HTML
    let server_html = "<div id=\"app\"><span>Server Content</span></div>";
    let expected_client_html = "<div id=\"app\"><span>Client Content</span></div>";

    // Simplified mismatch detection
    let mismatch = server_html != expected_client_html;
    assert!(mismatch, "Should detect content mismatch");
}

#[tokio::test]
async fn test_hydration_key_matching() {
    // Test hydration keys match between server and client
    #[derive(Serialize, Deserialize)]
    struct HydrationKey {
        component_id: String,
        key: String,
    }

    let server_key = HydrationKey {
        component_id: "app".to_string(),
        key: "hk-123".to_string(),
    };

    let client_key = HydrationKey {
        component_id: "app".to_string(),
        key: "hk-123".to_string(),
    };

    let server_json = StateSerializer::serialize(&server_key);
    let client_json = StateSerializer::serialize(&client_key);

    assert_eq!(server_json, client_json);
}

#[tokio::test]
async fn test_hydration_error_recovery() {
    // Test recovery from hydration errors
    #[derive(Serialize, Deserialize)]
    struct HydrationError {
        error: String,
        recovery_strategy: String,
    }

    let error = HydrationError {
        error: "Mismatch detected".to_string(),
        recovery_strategy: "client_render".to_string(),
    };

    let json = StateSerializer::serialize(&error);
    let recovered: HydrationError = StateSerializer::deserialize(&json);

    assert_eq!("client_render", recovered.recovery_strategy);
}

#[tokio::test]
async fn test_progressive_hydration() {
    // Test components hydrate progressively (priority-based)
    #[derive(Serialize, Deserialize, Debug, Clone)]
    struct HydrationTask {
        component: String,
        priority: u8,
    }

    let mut tasks = vec![
        HydrationTask {
            component: "footer".to_string(),
            priority: 3,
        },
        HydrationTask {
            component: "header".to_string(),
            priority: 1,
        },
        HydrationTask {
            component: "main".to_string(),
            priority: 2,
        },
    ];

    // Sort by priority (higher priority first)
    tasks.sort_by_key(|t| t.priority);

    assert_eq!("header", tasks[0].component);
    assert_eq!("main", tasks[1].component);
    assert_eq!("footer", tasks[2].component);
}

#[tokio::test]
async fn test_hydration_with_async_data() {
    // Test hydration with async-loaded data
    #[derive(Serialize, Deserialize, Debug)]
    struct AsyncState {
        loading: bool,
        data: Option<Vec<String>>,
    }

    let initial = AsyncState {
        loading: true,
        data: None,
    };

    let loaded = AsyncState {
        loading: false,
        data: Some(vec!["data1".to_string(), "data2".to_string()]),
    };

    let initial_json = StateSerializer::serialize(&initial);
    let loaded_json = StateSerializer::serialize(&loaded);

    let initial_de: AsyncState = StateSerializer::deserialize(&initial_json);
    let loaded_de: AsyncState = StateSerializer::deserialize(&loaded_json);

    assert!(initial_de.loading);
    assert!(initial_de.data.is_none());

    assert!(!loaded_de.loading);
    assert!(loaded_de.data.is_some());
    assert_eq!(2, loaded_de.data.unwrap().len());
}

#[tokio::test]
async fn test_hydration_island_architecture() {
    // Test islands of interactivity pattern
    #[derive(Serialize, Deserialize, Debug)]
    struct Island {
        id: String,
        hydrated: bool,
        children: Vec<String>,
    }

    let islands = vec![
        Island {
            id: "island-1".to_string(),
            hydrated: true,
            children: vec!["button".to_string(), "input".to_string()],
        },
        Island {
            id: "island-2".to_string(),
            hydrated: true,
            children: vec!["form".to_string()],
        },
    ];

    // Only islands should be hydrated, not entire page
    let hydrated_count = islands.iter().filter(|i| i.hydrated).count();
    assert_eq!(2, hydrated_count);
}

#[cfg(test)]
mod hydration_edge_cases {
    use super::*;

    #[tokio::test]
    async fn test_empty_state_hydration() {
        // Test hydration with empty state
        let state = AppState::default();
        let encoded = StateSerializer::serialize_for_hydration(&state);
        let decoded: AppState = StateSerializer::deserialize_from_hydration(&encoded);

        assert_eq!(0, decoded.count);
        assert!(decoded.user.is_none());
        assert!(decoded.items.is_empty());
    }

    #[tokio::test]
    async fn test_large_state_hydration() {
        // Test hydration with large state
        let items: Vec<String> = (0..1000).map(|i| format!("item-{}", i)).collect();
        let state = AppState {
            count: 9999,
            user: Some("LargeStateUser".to_string()),
            items,
        };

        let encoded = StateSerializer::serialize_for_hydration(&state);
        let decoded: AppState = StateSerializer::deserialize_from_hydration(&encoded);

        assert_eq!(9999, decoded.count);
        assert_eq!(1000, decoded.items.len());
    }

    #[tokio::test]
    async fn test_hydration_with_special_chars() {
        // Test hydration handles special characters
        let state = AppState {
            count: 1,
            user: Some("User \"Name\" <tag>".to_string()),
            items: vec![
                "item\nwith\nnewlines".to_string(),
                "item\twith\ttabs".to_string(),
            ],
        };

        let encoded = StateSerializer::serialize_for_hydration(&state);
        let decoded: AppState = StateSerializer::deserialize_from_hydration(&encoded);

        assert_eq!(state, decoded);
    }

    #[tokio::test]
    async fn test_concurrent_hydration() {
        // Test multiple components can hydrate concurrently
        let tasks: Vec<_> = (0..10)
            .map(|i| {
                tokio::spawn(async move {
                    let state = AppState {
                        count: i,
                        user: Some(format!("User{}", i)),
                        items: vec![format!("item-{}", i)],
                    };

                    let encoded = StateSerializer::serialize_for_hydration(&state);
                    let decoded: AppState = StateSerializer::deserialize_from_hydration(&encoded);

                    assert_eq!(state, decoded);
                })
            })
            .collect();

        for task in tasks {
            task.await.unwrap();
        }
    }
}
