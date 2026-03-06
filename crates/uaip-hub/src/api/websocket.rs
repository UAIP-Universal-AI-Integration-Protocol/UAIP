//! WebSocket API endpoints

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc, time::Duration};
use tokio::sync::{broadcast, RwLock};
use tracing::{debug, error, info, warn};

use crate::api::rest::AppState;

/// WebSocket session ID
pub type SessionId = String;

/// WebSocket session manager
pub struct SessionManager {
    /// Active sessions (session_id -> sender)
    sessions: Arc<RwLock<HashMap<SessionId, broadcast::Sender<WsMessage>>>>,
}

impl SessionManager {
    /// Create a new session manager
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a new session
    pub async fn register(&self, session_id: SessionId) -> broadcast::Receiver<WsMessage> {
        let mut sessions = self.sessions.write().await;
        let (tx, rx) = broadcast::channel(100);
        sessions.insert(session_id.clone(), tx);
        debug!("Registered WebSocket session: {}", session_id);
        rx
    }

    /// Unregister a session
    pub async fn unregister(&self, session_id: &str) {
        let mut sessions = self.sessions.write().await;
        sessions.remove(session_id);
        debug!("Unregistered WebSocket session: {}", session_id);
    }

    /// Broadcast message to all sessions
    pub async fn broadcast(&self, message: WsMessage) {
        let sessions = self.sessions.read().await;
        for tx in sessions.values() {
            let _ = tx.send(message.clone());
        }
    }

    /// Send message to specific session
    pub async fn send_to_session(&self, session_id: &str, message: WsMessage) {
        let sessions = self.sessions.read().await;
        if let Some(tx) = sessions.get(session_id) {
            let _ = tx.send(message);
        }
    }

    /// Get number of active sessions
    pub async fn session_count(&self) -> usize {
        let sessions = self.sessions.read().await;
        sessions.len()
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}

lazy_static! {
    static ref GLOBAL_SESSION_MANAGER: Arc<SessionManager> = Arc::new(SessionManager::new());
}

/// Return number of active global WebSocket sessions.
pub async fn active_session_count() -> usize {
    GLOBAL_SESSION_MANAGER.session_count().await
}

/// Broadcast a server shutdown notice to all connected WebSocket sessions.
pub async fn broadcast_shutdown_notice() {
    GLOBAL_SESSION_MANAGER
        .broadcast(WsMessage::Error {
            code: "SERVER_SHUTDOWN".to_string(),
            message: "Server is shutting down, connection will close".to_string(),
        })
        .await;
}

/// WebSocket message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsMessage {
    /// Subscribe to device events
    Subscribe { device_id: String },
    /// Unsubscribe from device events
    Unsubscribe { device_id: String },
    /// Device telemetry data
    Telemetry {
        device_id: String,
        timestamp: String,
        data: serde_json::Value,
    },
    /// Device command
    Command {
        device_id: String,
        action: String,
        parameters: Option<serde_json::Value>,
    },
    /// Device event notification
    Event {
        device_id: String,
        event_type: String,
        data: serde_json::Value,
    },
    /// Heartbeat/ping
    Ping,
    /// Heartbeat/pong
    Pong,
    /// Error message
    Error { code: String, message: String },
    /// Success acknowledgment
    Ack {
        request_id: Option<String>,
        message: String,
    },
}

/// WebSocket upgrade handler
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

/// Handle WebSocket connection
async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let session_id = uuid::Uuid::new_v4().to_string();
    info!("New WebSocket connection: {}", session_id);

    // Use shared session manager so broadcast and point-to-point delivery are global.
    let session_manager = GLOBAL_SESSION_MANAGER.clone();
    let mut rx = session_manager.register(session_id.clone()).await;

    let (mut sender, mut receiver) = socket.split();

    // Task for sending messages to client
    let session_id_clone = session_id.clone();
    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            let text = match serde_json::to_string(&msg) {
                Ok(json) => json,
                Err(e) => {
                    error!("Failed to serialize message: {}", e);
                    continue;
                }
            };

            if sender.send(Message::Text(text)).await.is_err() {
                warn!("Failed to send message to session: {}", session_id_clone);
                break;
            }
        }
    });

    // Task for receiving messages from client
    let session_id_clone = session_id.clone();
    let session_manager_clone = session_manager.clone();
    let state_clone = state.clone();
    let recv_task = tokio::spawn(async move {
        // Heartbeat timer
        let mut heartbeat_interval = tokio::time::interval(Duration::from_secs(30));

        loop {
            tokio::select! {
                // Receive messages from client
                Some(result) = receiver.next() => {
                    match result {
                        Ok(msg) => {
                            if let Err(e) = handle_message(
                                msg,
                                &session_id_clone,
                                &session_manager_clone,
                                &state_clone,
                            )
                            .await
                            {
                                error!("Error handling message: {}", e);
                            }
                        }
                        Err(e) => {
                            warn!("WebSocket error: {}", e);
                            break;
                        }
                    }
                }
                // Send periodic heartbeat
                _ = heartbeat_interval.tick() => {
                    session_manager_clone
                        .send_to_session(&session_id_clone, WsMessage::Ping)
                        .await;
                }
            }
        }
    });

    // Wait for either task to finish
    tokio::select! {
        _ = send_task => {
            debug!("Send task completed for session: {}", session_id);
        }
        _ = recv_task => {
            debug!("Receive task completed for session: {}", session_id);
        }
    }

    // Clean up session
    session_manager.unregister(&session_id).await;
    info!("WebSocket connection closed: {}", session_id);
}

/// Handle incoming WebSocket message
async fn handle_message(
    msg: Message,
    session_id: &str,
    session_manager: &SessionManager,
    state: &Arc<AppState>,
) -> Result<(), String> {
    match msg {
        Message::Text(text) => {
            debug!("Received text message from {}: {}", session_id, text);

            let ws_message: WsMessage = serde_json::from_str(&text)
                .map_err(|e| format!("Failed to parse message: {}", e))?;

            match ws_message {
                WsMessage::Subscribe { device_id } => {
                    info!("Session {} subscribed to device: {}", session_id, device_id);
                    session_manager
                        .send_to_session(
                            session_id,
                            WsMessage::Ack {
                                request_id: None,
                                message: format!("Subscribed to device: {}", device_id),
                            },
                        )
                        .await;
                }
                WsMessage::Unsubscribe { device_id } => {
                    info!(
                        "Session {} unsubscribed from device: {}",
                        session_id, device_id
                    );
                    session_manager
                        .send_to_session(
                            session_id,
                            WsMessage::Ack {
                                request_id: None,
                                message: format!("Unsubscribed from device: {}", device_id),
                            },
                        )
                        .await;
                }
                WsMessage::Command {
                    device_id,
                    action,
                    parameters,
                } => {
                    info!(
                        "Received command from {}: {} on device {}",
                        session_id, action, device_id
                    );

                    let message_id = format!("msg_{}", uuid::Uuid::new_v4());
                    let correlation_id = uuid::Uuid::new_v4().to_string();
                    let payload = parameters.unwrap_or_else(|| serde_json::json!({}));
                    let mut status = "queued".to_string();

                    if let Some(db_pool) = state.db_pool.as_ref() {
                        if let Err(e) = sqlx::query(
                            "INSERT INTO message_log (
                                id, message_id, correlation_id, sender_id, recipient_id,
                                action, qos_level, priority, status, payload
                             )
                             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
                        )
                        .bind(uuid::Uuid::new_v4())
                        .bind(&message_id)
                        .bind(&correlation_id)
                        .bind(session_id)
                        .bind(&device_id)
                        .bind(&action)
                        .bind(1_i16)
                        .bind("normal")
                        .bind("queued")
                        .bind(payload.clone())
                        .execute(db_pool)
                        .await
                        {
                            error!(
                                "Failed to persist WS command {} for {}: {}",
                                action, device_id, e
                            );
                        }
                    }

                    if let Some(nats_client) = state.nats_client.as_ref() {
                        let subject = format!("uaip.device.{}", device_id);
                        let outbound = serde_json::json!({
                            "type": "command",
                            "message_id": message_id,
                            "correlation_id": correlation_id,
                            "device_id": device_id.clone(),
                            "action": action.clone(),
                            "parameters": payload,
                            "timestamp": chrono::Utc::now().to_rfc3339(),
                            "sender": session_id
                        });

                        let bytes = serde_json::to_vec(&outbound)
                            .map_err(|e| format!("Failed to serialize command: {}", e))?;

                        match nats_client.publish(subject, bytes.into()).await {
                            Ok(_) => {
                                status = "sent".to_string();
                                if let Some(db_pool) = state.db_pool.as_ref() {
                                    let _ = sqlx::query(
                                        "UPDATE message_log SET status = $1 WHERE message_id = $2",
                                    )
                                    .bind("sent")
                                    .bind(&message_id)
                                    .execute(db_pool)
                                    .await;
                                }
                            }
                            Err(e) => {
                                status = "publish_failed".to_string();
                                warn!(
                                    "Failed to publish command {} to device {} via NATS: {}",
                                    action, device_id, e
                                );
                                if let Some(db_pool) = state.db_pool.as_ref() {
                                    let _ = sqlx::query(
                                        "UPDATE message_log SET status = $1 WHERE message_id = $2",
                                    )
                                    .bind("failed")
                                    .bind(&message_id)
                                    .execute(db_pool)
                                    .await;
                                }
                            }
                        }
                    }

                    session_manager
                        .send_to_session(
                            session_id,
                            WsMessage::Ack {
                                request_id: Some(message_id),
                                message: format!(
                                    "Command processed for device: {} (status: {})",
                                    device_id, status
                                ),
                            },
                        )
                        .await;
                }
                WsMessage::Pong => {
                    debug!("Received pong from session: {}", session_id);
                }
                _ => {
                    warn!("Unhandled message type from session: {}", session_id);
                }
            }

            Ok(())
        }
        Message::Binary(_) => {
            debug!("Received binary message from session: {}", session_id);
            Ok(())
        }
        Message::Ping(_) => {
            debug!("Received ping from session: {}", session_id);
            Ok(())
        }
        Message::Pong(_) => {
            debug!("Received pong from session: {}", session_id);
            Ok(())
        }
        Message::Close(_) => {
            info!("Received close message from session: {}", session_id);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_session_manager_creation() {
        let manager = SessionManager::new();
        assert_eq!(manager.session_count().await, 0);
    }

    #[tokio::test]
    async fn test_session_registration() {
        let manager = SessionManager::new();
        let session_id = "test-session-1".to_string();

        let _rx = manager.register(session_id.clone()).await;
        assert_eq!(manager.session_count().await, 1);

        manager.unregister(&session_id).await;
        assert_eq!(manager.session_count().await, 0);
    }

    #[tokio::test]
    async fn test_ws_message_serialization() {
        let msg = WsMessage::Subscribe {
            device_id: "device-001".to_string(),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("subscribe"));
        assert!(json.contains("device-001"));
    }

    #[tokio::test]
    async fn test_ws_message_deserialization() {
        let json = r#"{"type":"subscribe","device_id":"device-001"}"#;
        let msg: WsMessage = serde_json::from_str(json).unwrap();

        match msg {
            WsMessage::Subscribe { device_id } => {
                assert_eq!(device_id, "device-001");
            }
            _ => panic!("Wrong message type"),
        }
    }

    #[tokio::test]
    async fn test_telemetry_message() {
        let msg = WsMessage::Telemetry {
            device_id: "device-001".to_string(),
            timestamp: "2024-01-01T00:00:00Z".to_string(),
            data: serde_json::json!({"temperature": 25.5}),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("telemetry"));
        assert!(json.contains("temperature"));
    }

    #[tokio::test]
    async fn test_heartbeat_messages() {
        let ping = WsMessage::Ping;
        let pong = WsMessage::Pong;

        let ping_json = serde_json::to_string(&ping).unwrap();
        let pong_json = serde_json::to_string(&pong).unwrap();

        assert!(ping_json.contains("ping"));
        assert!(pong_json.contains("pong"));
    }

    #[tokio::test]
    async fn test_error_message() {
        let msg = WsMessage::Error {
            code: "INVALID_DEVICE".to_string(),
            message: "Device not found".to_string(),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("error"));
        assert!(json.contains("INVALID_DEVICE"));
    }
}
