//! LiveReload WebSocket server implementation
//!
//! Manages WebSocket connections from browser clients and broadcasts
//! reload messages when files change during development.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, RwLock};
use tokio::time::{interval, timeout};
use tokio_tungstenite::{
    accept_async,
    tungstenite::{Error as WsError, Message},
};
use uuid::Uuid;

/// Default LiveReload WebSocket port
pub const DEFAULT_LIVERELOAD_PORT: u16 = 3001;

/// Client timeout duration (30 seconds without pong)
#[allow(dead_code)]
const CLIENT_TIMEOUT: Duration = Duration::from_secs(30);

/// Ping interval (15 seconds)
const PING_INTERVAL: Duration = Duration::from_secs(15);

/// Broadcast channel capacity
const BROADCAST_CAPACITY: usize = 100;

/// LiveReload message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ReloadMessage {
    /// Request full page reload
    Reload {
        reason: String,
        path: Option<String>,
    },
    /// Ping to check connection health
    Ping,
    /// Pong response from client
    Pong,
    /// Client connected notification
    Connected { client_id: String },
}

/// Connected client information
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct ClientInfo {
    id: String,
    addr: SocketAddr,
    connected_at: std::time::Instant,
}

/// LiveReload WebSocket server
pub struct LiveReloadServer {
    /// Server address
    addr: SocketAddr,
    /// Broadcast channel for reload messages
    tx: broadcast::Sender<ReloadMessage>,
    /// Connected clients
    clients: Arc<RwLock<HashMap<String, ClientInfo>>>,
    /// Shutdown signal
    shutdown: Arc<RwLock<bool>>,
}

impl LiveReloadServer {
    /// Create new LiveReload server
    pub fn new(port: u16) -> Result<Self> {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let (tx, _rx) = broadcast::channel(BROADCAST_CAPACITY);

        Ok(Self {
            addr,
            tx,
            clients: Arc::new(RwLock::new(HashMap::new())),
            shutdown: Arc::new(RwLock::new(false)),
        })
    }

    /// Create server with default port
    pub fn default() -> Result<Self> {
        Self::new(DEFAULT_LIVERELOAD_PORT)
    }

    /// Get broadcast sender for sending reload messages
    pub fn sender(&self) -> broadcast::Sender<ReloadMessage> {
        self.tx.clone()
    }

    /// Get number of connected clients
    pub async fn client_count(&self) -> usize {
        self.clients.read().await.len()
    }

    /// Broadcast reload message to all clients
    ///
    /// Returns the number of clients that received the message.
    /// Returns Ok(0) if there are no connected clients.
    pub fn broadcast_reload(&self, reason: &str, path: Option<String>) -> Result<usize> {
        let msg = ReloadMessage::Reload {
            reason: reason.to_string(),
            path,
        };

        // broadcast::send returns Err when there are no receivers,
        // which is fine - just means no clients connected
        match self.tx.send(msg) {
            Ok(count) => Ok(count),
            Err(_) => Ok(0), // No receivers, not an error
        }
    }

    /// Start the LiveReload server
    pub async fn start(self: Arc<Self>) -> Result<()> {
        let listener = TcpListener::bind(&self.addr)
            .await
            .context(format!("Failed to bind to {}", self.addr))?;

        tracing::info!("🔄 LiveReload server listening on {}", self.addr);

        loop {
            // Check shutdown signal
            if *self.shutdown.read().await {
                tracing::info!("LiveReload server shutting down");
                break;
            }

            // Accept connection with timeout to check shutdown signal
            let accept_result = timeout(Duration::from_secs(1), listener.accept()).await;

            match accept_result {
                Ok(Ok((stream, addr))) => {
                    let server = Arc::clone(&self);
                    tokio::spawn(async move {
                        if let Err(e) = server.handle_connection(stream, addr).await {
                            tracing::debug!("Connection error from {}: {}", addr, e);
                        }
                    });
                }
                Ok(Err(e)) => {
                    tracing::error!("Failed to accept connection: {}", e);
                }
                Err(_) => {
                    // Timeout - continue loop to check shutdown
                    continue;
                }
            }
        }

        Ok(())
    }

    /// Shutdown the server gracefully
    pub async fn shutdown(&self) {
        *self.shutdown.write().await = true;
        tracing::info!("LiveReload server shutdown requested");
    }

    /// Handle individual WebSocket connection
    async fn handle_connection(&self, stream: TcpStream, addr: SocketAddr) -> Result<()> {
        // Upgrade to WebSocket
        let ws_stream = accept_async(stream)
            .await
            .context("WebSocket handshake failed")?;

        let (mut ws_sender, mut ws_receiver) = ws_stream.split();

        // Generate client ID
        let client_id = Uuid::new_v4().to_string();
        let client_info = ClientInfo {
            id: client_id.clone(),
            addr,
            connected_at: std::time::Instant::now(),
        };

        // Register client
        self.clients.write().await.insert(client_id.clone(), client_info);
        tracing::debug!("Client connected: {} from {}", client_id, addr);

        // Subscribe to broadcast channel
        let mut rx = self.tx.subscribe();

        // Send connected message to client
        let connected_msg = ReloadMessage::Connected {
            client_id: client_id.clone(),
        };
        if let Ok(json) = serde_json::to_string(&connected_msg) {
            let _ = ws_sender.send(Message::Text(json)).await;
        }

        // Spawn ping task
        let ping_tx = self.tx.clone();
        tokio::spawn(async move {
            let mut interval = interval(PING_INTERVAL);
            loop {
                interval.tick().await;
                if ping_tx.send(ReloadMessage::Ping).is_err() {
                    break;
                }
            }
        });

        // Main message loop
        let result: Result<()> = async {
            loop {
                tokio::select! {
                    // Receive from broadcast channel
                    msg = rx.recv() => {
                        match msg {
                            Ok(reload_msg) => {
                                let json = serde_json::to_string(&reload_msg)
                                    .context("Failed to serialize message")?;

                                ws_sender
                                    .send(Message::Text(json))
                                    .await
                                    .context("Failed to send message to client")?;
                            }
                            Err(broadcast::error::RecvError::Lagged(n)) => {
                                tracing::warn!("Client {} lagged by {} messages", client_id, n);
                            }
                            Err(broadcast::error::RecvError::Closed) => {
                                break;
                            }
                        }
                    }

                    // Receive from WebSocket client
                    msg = ws_receiver.next() => {
                        match msg {
                            Some(Ok(Message::Text(text))) => {
                                // Handle client messages (pong, etc.)
                                if let Ok(client_msg) = serde_json::from_str::<ReloadMessage>(&text) {
                                    match client_msg {
                                        ReloadMessage::Pong => {
                                            tracing::trace!("Received pong from {}", client_id);
                                        }
                                        _ => {
                                            tracing::debug!("Received message from {}: {:?}", client_id, client_msg);
                                        }
                                    }
                                }
                            }
                            Some(Ok(Message::Close(_))) => {
                                tracing::debug!("Client {} closed connection", client_id);
                                break;
                            }
                            Some(Ok(Message::Ping(data))) => {
                                ws_sender.send(Message::Pong(data)).await?;
                            }
                            Some(Err(e)) => {
                                if !matches!(e, WsError::ConnectionClosed | WsError::AlreadyClosed) {
                                    tracing::debug!("WebSocket error from {}: {}", client_id, e);
                                }
                                break;
                            }
                            None => {
                                break;
                            }
                            _ => {}
                        }
                    }
                }
            }
            Ok(())
        }
        .await;

        // Cleanup: remove client
        self.clients.write().await.remove(&client_id);
        tracing::debug!("Client disconnected: {} ({})", client_id, addr);

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_server_creation() {
        let server = LiveReloadServer::new(0).unwrap();
        assert_eq!(server.client_count().await, 0);
    }

    #[tokio::test]
    async fn test_broadcast_reload() {
        let server = LiveReloadServer::new(0).unwrap();
        let result = server.broadcast_reload("test", Some("file.rs".to_string()));
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_server_start_and_shutdown() {
        let server = Arc::new(LiveReloadServer::new(0).unwrap());
        let server_clone = Arc::clone(&server);

        // Start server in background
        let handle = tokio::spawn(async move {
            server_clone.start().await
        });

        // Give it a moment to start
        tokio::time::sleep(Duration::from_millis(100)).await;

        // Shutdown
        server.shutdown().await;

        // Wait for server to finish
        let result = tokio::time::timeout(Duration::from_secs(5), handle).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_message_serialization() {
        let msg = ReloadMessage::Reload {
            reason: "file_changed".to_string(),
            path: Some("src/main.rs".to_string()),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("reload"));
        assert!(json.contains("file_changed"));
        assert!(json.contains("src/main.rs"));

        let parsed: ReloadMessage = serde_json::from_str(&json).unwrap();
        match parsed {
            ReloadMessage::Reload { reason, path } => {
                assert_eq!(reason, "file_changed");
                assert_eq!(path, Some("src/main.rs".to_string()));
            }
            _ => panic!("Wrong message type"),
        }
    }

    #[tokio::test]
    async fn test_ping_message() {
        let msg = ReloadMessage::Ping;
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("ping"));
    }

    #[tokio::test]
    async fn test_connected_message() {
        let msg = ReloadMessage::Connected {
            client_id: "test-123".to_string(),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("connected"));
        assert!(json.contains("test-123"));
    }
}
