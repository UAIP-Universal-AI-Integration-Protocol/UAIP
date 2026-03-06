//! System management handlers (backup/export).

use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};
use uaip_core::error::UaipError;
use uuid::Uuid;

use crate::api::rest::{ApiResult, AppState};

const BACKUP_TABLES: &[&str] = &[
    "users",
    "ai_agents",
    "devices",
    "message_log",
    "audit_log",
    "ai_sessions",
    "media_files",
];

#[derive(Debug, Default, Deserialize)]
pub struct BackupRequest {
    pub include_data: Option<bool>,
    pub max_rows_per_table: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct BackupTableSummary {
    pub table: String,
    pub row_count: i64,
    pub sampled_rows: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct BackupResponse {
    pub backup_id: String,
    pub created_at: String,
    pub file_path: String,
    pub include_data: bool,
    pub max_rows_per_table: i64,
    pub tables: Vec<BackupTableSummary>,
    pub redis_connected: bool,
    pub nats_connected: bool,
    pub warnings: Vec<String>,
}

/// Create a JSON backup snapshot under local `backups/`.
pub async fn create_system_backup(
    State(state): State<Arc<AppState>>,
    Json(request): Json<BackupRequest>,
) -> ApiResult<Json<BackupResponse>> {
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let include_data = request.include_data.unwrap_or(false);
    let max_rows = request.max_rows_per_table.unwrap_or(100).clamp(1, 1000);
    let created_at = chrono::Utc::now();
    let backup_id = Uuid::new_v4().to_string();

    let mut tables = Vec::new();
    let mut warnings = Vec::new();

    for table in BACKUP_TABLES {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(
                SELECT 1 FROM information_schema.tables
                WHERE table_schema = 'public' AND table_name = $1
            )",
        )
        .bind(table)
        .fetch_one(db_pool)
        .await
        .map_err(|e| {
            UaipError::InternalError(format!("Failed to inspect table '{}': {}", table, e))
        })?;

        if !exists {
            warnings.push(format!("Skipped missing table '{}'", table));
            continue;
        }

        let count_sql = format!("SELECT COUNT(*) FROM {}", table);
        let row_count: i64 = sqlx::query_scalar(&count_sql)
            .fetch_one(db_pool)
            .await
            .map_err(|e| UaipError::InternalError(format!("Failed to count '{}': {}", table, e)))?;

        let sampled_rows = if include_data {
            let sample_sql = format!(
                "SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]'::jsonb)
                 FROM (SELECT * FROM {} LIMIT $1) t",
                table
            );
            let sample: serde_json::Value = sqlx::query_scalar(&sample_sql)
                .bind(max_rows)
                .fetch_one(db_pool)
                .await
                .map_err(|e| {
                    UaipError::InternalError(format!("Failed to sample '{}': {}", table, e))
                })?;
            Some(sample)
        } else {
            None
        };

        tables.push(BackupTableSummary {
            table: (*table).to_string(),
            row_count,
            sampled_rows,
        });
    }

    let redis_connected = if let Some(redis_client) = state.redis_client.as_ref() {
        match redis_client.get_multiplexed_async_connection().await {
            Ok(mut conn) => redis::cmd("DBSIZE")
                .query_async::<i64>(&mut conn)
                .await
                .is_ok(),
            Err(_) => false,
        }
    } else {
        false
    };

    let nats_connected = state
        .nats_client
        .as_ref()
        .map(|c| c.connection_state() == async_nats::connection::State::Connected)
        .unwrap_or(false);

    let backup_doc = serde_json::json!({
        "backup_id": backup_id,
        "created_at": created_at.to_rfc3339(),
        "source": "uaip-hub",
        "include_data": include_data,
        "max_rows_per_table": max_rows,
        "tables": tables,
        "dependencies": {
            "redis_connected": redis_connected,
            "nats_connected": nats_connected
        },
        "warnings": warnings
    });

    let backup_dir = std::env::var("UAIP_BACKUP_DIR").unwrap_or_else(|_| "backups".to_string());
    let mut path = PathBuf::from(backup_dir);
    tokio::fs::create_dir_all(&path).await.map_err(|e| {
        UaipError::InternalError(format!("Failed to create backup directory: {}", e))
    })?;

    let file_name = format!(
        "backup_{}_{}.json",
        backup_id,
        created_at.format("%Y%m%dT%H%M%SZ")
    );
    path.push(file_name);

    let serialized = serde_json::to_vec_pretty(&backup_doc).map_err(|e| {
        UaipError::InternalError(format!("Failed to serialize backup payload: {}", e))
    })?;
    tokio::fs::write(&path, serialized)
        .await
        .map_err(|e| UaipError::InternalError(format!("Failed to write backup file: {}", e)))?;

    Ok(Json(BackupResponse {
        backup_id,
        created_at: created_at.to_rfc3339(),
        file_path: path.to_string_lossy().to_string(),
        include_data,
        max_rows_per_table: max_rows,
        tables,
        redis_connected,
        nats_connected,
        warnings,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_backup_requires_database() {
        let state = Arc::new(AppState::new());
        let result = create_system_backup(State(state), Json(BackupRequest::default())).await;
        assert!(result.is_err());
    }
}
