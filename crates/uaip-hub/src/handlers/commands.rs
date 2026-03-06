//! Message and command routing handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use uaip_core::error::UaipError;

use crate::api::rest::ApiResult;
use crate::api::rest::AppState;

#[derive(Debug, Deserialize)]
pub struct SendMessageRequest {
    pub recipient_id: String,
    pub action: String,
    pub payload: Option<serde_json::Value>,
    pub qos_level: Option<i16>,
    pub priority: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SendMessageResponse {
    pub message_id: String,
    pub status: String,
    pub queued_at: String,
}

#[derive(Debug, Serialize)]
pub struct MessageStatusResponse {
    pub message_id: String,
    pub status: String,
    pub recipient_id: String,
    pub action: String,
    pub created_at: String,
}

/// Queue a message into `message_log`.
pub async fn send_message(
    State(state): State<Arc<AppState>>,
    Json(request): Json<SendMessageRequest>,
) -> ApiResult<Json<SendMessageResponse>> {
    if request.recipient_id.trim().is_empty() {
        return Err(UaipError::InvalidParameter("recipient_id cannot be empty".to_string()).into());
    }
    if request.action.trim().is_empty() {
        return Err(UaipError::InvalidParameter("action cannot be empty".to_string()).into());
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let message_id = format!("msg_{}", uuid::Uuid::new_v4());
    let correlation_id = uuid::Uuid::new_v4().to_string();
    let priority = request.priority.as_deref().unwrap_or("normal");
    let qos_level = request.qos_level.unwrap_or(1);

    sqlx::query(
        "INSERT INTO message_log (
            id, message_id, correlation_id, sender_id, recipient_id,
            action, qos_level, priority, status, payload
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(uuid::Uuid::new_v4())
    .bind(&message_id)
    .bind(correlation_id)
    .bind("hub")
    .bind(&request.recipient_id)
    .bind(&request.action)
    .bind(qos_level)
    .bind(priority)
    .bind("queued")
    .bind(request.payload.unwrap_or_else(|| serde_json::json!({})))
    .execute(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to queue message {}: {}", message_id, e);
        UaipError::InternalError("Failed to queue message".to_string())
    })?;

    Ok(Json(SendMessageResponse {
        message_id,
        status: "queued".to_string(),
        queued_at: chrono::Utc::now().to_rfc3339(),
    }))
}

/// Retrieve message status from `message_log`.
pub async fn get_message_status(
    State(state): State<Arc<AppState>>,
    Path(message_id): Path<String>,
) -> ApiResult<Json<MessageStatusResponse>> {
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let row = sqlx::query(
        "SELECT message_id, status, recipient_id, action, created_at
         FROM message_log
         WHERE message_id = $1",
    )
    .bind(&message_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to query message {}: {}", message_id, e);
        UaipError::InternalError("Failed to query message status".to_string())
    })?
    .ok_or_else(|| UaipError::NotFound(format!("Message '{}' not found", message_id)))?;

    use sqlx::Row;
    let created_at: chrono::DateTime<chrono::Utc> = row
        .try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")
        .map_err(|e| {
            tracing::error!("Invalid created_at type for {}: {}", message_id, e);
            UaipError::InternalError("Invalid message status row".to_string())
        })?;

    Ok(Json(MessageStatusResponse {
        message_id: row.try_get("message_id").unwrap_or_default(),
        status: row.try_get("status").unwrap_or_default(),
        recipient_id: row.try_get("recipient_id").unwrap_or_default(),
        action: row.try_get("action").unwrap_or_default(),
        created_at: created_at.to_rfc3339(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_send_message_missing_recipient() {
        let state = Arc::new(AppState::new());
        let req = SendMessageRequest {
            recipient_id: String::new(),
            action: "turn_on".to_string(),
            payload: None,
            qos_level: None,
            priority: None,
        };

        let result = send_message(State(state), Json(req)).await;
        assert!(result.is_err());
    }
}
