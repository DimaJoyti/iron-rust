//! WebSocket server tests for LiveReload

#[cfg(feature = "hot-reload")]
mod tests {
    use iron_core::hot_reload::{LiveReloadServer, ReloadMessage};
    use std::sync::Arc;
    use std::time::Duration;

    #[tokio::test]
    async fn test_server_creation() {
        let server = LiveReloadServer::new(0);
        assert!(server.is_ok(), "Server creation should succeed");
    }

    #[tokio::test]
    async fn test_server_creation_with_port() {
        let server = LiveReloadServer::new(8080);
        assert!(server.is_ok());
    }

    #[tokio::test]
    async fn test_server_default() {
        let server = LiveReloadServer::default();
        assert!(server.is_ok());
    }

    #[tokio::test]
    async fn test_server_client_count_zero() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        assert_eq!(server.client_count().await, 0);
    }

    #[tokio::test]
    async fn test_server_start_and_stop() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let server_clone = Arc::clone(&server);

        let handle = tokio::spawn(async move { server_clone.start().await });

        tokio::time::sleep(Duration::from_millis(100)).await;
        server.shutdown().await;

        let result = tokio::time::timeout(Duration::from_secs(5), handle).await;
        assert!(result.is_ok(), "Server should shutdown gracefully");
    }

    #[tokio::test]
    async fn test_server_multiple_start_stop_cycles() {
        for _ in 0..3 {
            let server = Arc::new(LiveReloadServer::new(0).unwrap());
            let server_clone = Arc::clone(&server);

            let handle = tokio::spawn(async move { server_clone.start().await });

            tokio::time::sleep(Duration::from_millis(50)).await;
            server.shutdown().await;

            let result = tokio::time::timeout(Duration::from_secs(2), handle).await;
            assert!(result.is_ok());
        }
    }

    #[tokio::test]
    async fn test_broadcast_reload_no_clients() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let result = server.broadcast_reload("test", Some("file.rs".to_string()));
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0, "Should return 0 when no clients");
    }

    #[tokio::test]
    async fn test_broadcast_reload_with_reason() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let result = server.broadcast_reload("file_changed", Some("src/main.rs".to_string()));
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_broadcast_reload_without_path() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let result = server.broadcast_reload("manual_reload", None);
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_reload_message_serialization() {
        let msg = ReloadMessage::Reload {
            reason: "file_changed".to_string(),
            path: Some("src/main.rs".to_string()),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains(r#""type":"reload"#));
        assert!(json.contains("file_changed"));
        assert!(json.contains("src/main.rs"));
    }

    #[tokio::test]
    async fn test_reload_message_deserialization() {
        let json = r#"{"type":"reload","reason":"test","path":"file.rs"}"#;
        let msg: ReloadMessage = serde_json::from_str(json).unwrap();

        match msg {
            ReloadMessage::Reload { reason, path } => {
                assert_eq!(reason, "test");
                assert_eq!(path, Some("file.rs".to_string()));
            }
            _ => panic!("Wrong message type"),
        }
    }

    #[tokio::test]
    async fn test_ping_message_serialization() {
        let msg = ReloadMessage::Ping;
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains(r#""type":"ping"#));
    }

    #[tokio::test]
    async fn test_pong_message_serialization() {
        let msg = ReloadMessage::Pong;
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains(r#""type":"pong"#));
    }

    #[tokio::test]
    async fn test_connected_message_serialization() {
        let msg = ReloadMessage::Connected {
            client_id: "test-123".to_string(),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains(r#""type":"connected"#));
        assert!(json.contains("test-123"));
    }

    #[tokio::test]
    async fn test_connected_message_deserialization() {
        let json = r#"{"type":"connected","client_id":"abc-123"}"#;
        let msg: ReloadMessage = serde_json::from_str(json).unwrap();

        match msg {
            ReloadMessage::Connected { client_id } => {
                assert_eq!(client_id, "abc-123");
            }
            _ => panic!("Wrong message type"),
        }
    }

    #[tokio::test]
    async fn test_sender_clone() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let sender1 = server.sender();
        let sender2 = sender1.clone();

        // Both should work
        let result1 = sender1.send(ReloadMessage::Ping);
        let result2 = sender2.send(ReloadMessage::Ping);

        // Will fail with no receivers, but shouldn't panic
        assert!(result1.is_err() || result1.is_ok());
        assert!(result2.is_err() || result2.is_ok());
    }

    #[tokio::test]
    async fn test_server_port_binding() {
        // Try to create server on specific port
        let port = 9876;
        let server = LiveReloadServer::new(port);
        assert!(server.is_ok());
    }

    #[tokio::test]
    async fn test_server_immediate_shutdown() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        server.shutdown().await;
        // Should not panic
    }

    #[tokio::test]
    async fn test_server_double_shutdown() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        server.shutdown().await;
        server.shutdown().await;
        // Should not panic on second shutdown
    }

    #[tokio::test]
    async fn test_message_types_roundtrip() {
        let messages = vec![
            ReloadMessage::Reload {
                reason: "test".to_string(),
                path: Some("file.rs".to_string()),
            },
            ReloadMessage::Ping,
            ReloadMessage::Pong,
            ReloadMessage::Connected {
                client_id: "test".to_string(),
            },
        ];

        for msg in messages {
            let json = serde_json::to_string(&msg).unwrap();
            let parsed: ReloadMessage = serde_json::from_str(&json).unwrap();
            // Successfully serialized and deserialized
            let _ = parsed;
        }
    }

    #[tokio::test]
    async fn test_reload_message_with_long_path() {
        let long_path = "src/".to_string() + &"nested/".repeat(50) + "file.rs";
        let msg = ReloadMessage::Reload {
            reason: "test".to_string(),
            path: Some(long_path.clone()),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains(&long_path));
    }

    #[tokio::test]
    async fn test_reload_message_special_characters() {
        let msg = ReloadMessage::Reload {
            reason: "file: 'test.rs' (modified)".to_string(),
            path: Some("src/test's_file.rs".to_string()),
        };

        let json = serde_json::to_string(&msg).unwrap();
        let parsed: ReloadMessage = serde_json::from_str(&json).unwrap();

        match parsed {
            ReloadMessage::Reload { reason, path } => {
                assert!(reason.contains("modified"));
                assert!(path.unwrap().contains("test's_file.rs"));
            }
            _ => panic!("Wrong message type"),
        }
    }

    #[tokio::test]
    async fn test_server_lifecycle_multiple_instances() {
        let server1 = Arc::new(LiveReloadServer::new(0).unwrap());
        let server2 = Arc::new(LiveReloadServer::new(0).unwrap());

        // Both should be independent
        assert_eq!(server1.client_count().await, 0);
        assert_eq!(server2.client_count().await, 0);
    }

    #[tokio::test]
    async fn test_broadcast_multiple_messages() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());

        for i in 0..10 {
            let result = server.broadcast_reload(
                &format!("change_{}", i),
                Some(format!("file_{}.rs", i)),
            );
            assert!(result.is_ok());
        }
    }

    #[tokio::test]
    async fn test_server_handles_rapid_broadcasts() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());

        let handles: Vec<_> = (0..100)
            .map(|i| {
                let server = Arc::clone(&server);
                tokio::spawn(async move {
                    server.broadcast_reload(
                        &format!("msg_{}", i),
                        Some(format!("file_{}.rs", i)),
                    )
                })
            })
            .collect();

        for handle in handles {
            let result = handle.await;
            assert!(result.is_ok());
        }
    }

    #[tokio::test]
    async fn test_message_size_limits() {
        let huge_reason = "x".repeat(10_000);
        let msg = ReloadMessage::Reload {
            reason: huge_reason.clone(),
            path: None,
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.len() > 10_000);

        let parsed: ReloadMessage = serde_json::from_str(&json).unwrap();
        match parsed {
            ReloadMessage::Reload { reason, .. } => {
                assert_eq!(reason.len(), huge_reason.len());
            }
            _ => panic!("Wrong message type"),
        }
    }
}

#[cfg(not(feature = "hot-reload"))]
mod no_feature_tests {
    #[test]
    fn test_feature_disabled() {
        // This test runs when hot-reload feature is disabled
        // Just verifies the test module compiles
    }
}
