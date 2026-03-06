//! Device management handlers with database integration

use axum::{
    extract::{Extension, Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use base64::Engine;
use lazy_static::lazy_static;
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, QueryBuilder};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;

use uaip_auth::certificate::CertificateValidator;
use uaip_core::error::UaipError;

use crate::api::rest::{
    ApiResult, AppState, CommandRequest, CommandResponse, DeviceInfo, DeviceListResponse,
    DeviceRegistrationRequest, DeviceRegistrationResponse,
};
use crate::request_context::{default_tenant_id, extract_tenant_header, RequestContext};

/// Query parameters for device listing
#[derive(Debug, Deserialize)]
pub struct DeviceListQuery {
    /// Filter by status (online, offline, error, maintenance, deactivated)
    #[serde(default)]
    pub status: Option<String>,

    /// Filter by manufacturer
    #[serde(default)]
    pub manufacturer: Option<String>,

    /// Page number (1-indexed)
    #[serde(default = "default_page")]
    pub page: i64,

    /// Items per page
    #[serde(default = "default_per_page")]
    pub per_page: i64,

    /// Sort by field (id, device_id, status, last_seen, registered_at)
    #[serde(default = "default_sort_by")]
    pub sort_by: String,

    /// Sort order (asc, desc)
    #[serde(default = "default_sort_order")]
    pub sort_order: String,
}

fn default_page() -> i64 {
    1
}

fn default_per_page() -> i64 {
    50
}

fn default_sort_by() -> String {
    "registered_at".to_string()
}

fn default_sort_order() -> String {
    "desc".to_string()
}

fn default_telemetry_limit() -> i64 {
    50
}

fn resolve_public_tenant(headers: Option<&HeaderMap>) -> uuid::Uuid {
    headers
        .and_then(extract_tenant_header)
        .unwrap_or_else(default_tenant_id)
}

fn require_device_scope(context: &RequestContext, action: &str) -> Result<(), UaipError> {
    if context.is_admin() {
        return Ok(());
    }

    if context.has_scope("device", action) {
        return Ok(());
    }

    Err(UaipError::AuthorizationFailed(format!(
        "Missing permission device:{}",
        action
    )))
}

/// Device record from database
#[derive(Debug, sqlx::FromRow)]
struct DeviceRow {
    #[allow(dead_code)]
    id: sqlx::types::Uuid,
    device_id: String,
    manufacturer: String,
    model: String,
    status: String,
    last_seen: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PendingDeviceRegistration {
    request: DeviceRegistrationRequest,
    tenant_id: uuid::Uuid,
    expires_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CompleteRegistrationRequest {
    pub device_id: String,
    pub challenge: String,
    pub signature: String,
    pub certificate_pem: String,
}

#[derive(Debug, Serialize)]
pub struct CompleteRegistrationResponse {
    pub device_id: String,
    pub status: String,
    pub registered_at: String,
}

#[derive(Debug, Deserialize)]
pub struct DeviceUpdateRequest {
    pub name: Option<String>,
    pub device_type: Option<String>,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub firmware_version: Option<String>,
    pub capabilities: Option<Vec<String>>,
    pub metadata: Option<serde_json::Value>,
    pub configuration: Option<serde_json::Value>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DeviceConfigUpdateRequest {
    pub configuration: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct DeviceCapabilitiesResponse {
    pub device_id: String,
    pub capabilities: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct DeviceStatusResponse {
    pub device_id: String,
    pub status: String,
    pub last_seen: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DeviceHealthResponse {
    pub device_id: String,
    pub status: String,
    pub health: String,
    pub last_seen: Option<String>,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct TelemetryIngestRequest {
    pub data: serde_json::Value,
    pub timestamp: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TelemetryIngestResponse {
    pub device_id: String,
    pub status: String,
    pub received_at: String,
}

#[derive(Debug, Deserialize)]
pub struct TelemetryQuery {
    #[serde(default = "default_telemetry_limit")]
    pub limit: i64,
}

#[derive(Debug, Serialize)]
pub struct TelemetryPoint {
    pub timestamp: String,
    pub data: serde_json::Value,
    pub source: String,
}

#[derive(Debug, Serialize)]
pub struct TelemetryResponse {
    pub device_id: String,
    pub points: Vec<TelemetryPoint>,
}

#[derive(Debug, sqlx::FromRow)]
struct TelemetryRow {
    created_at: chrono::DateTime<chrono::Utc>,
    payload: serde_json::Value,
}

lazy_static! {
    static ref PENDING_DEVICE_REGISTRATIONS: RwLock<HashMap<String, PendingDeviceRegistration>> =
        RwLock::new(HashMap::new());
}

fn normalize_status(status: &str) -> Option<String> {
    match status.trim().to_lowercase().as_str() {
        "online" => Some("online".to_string()),
        "offline" => Some("offline".to_string()),
        "error" => Some("error".to_string()),
        "maintenance" => Some("maintenance".to_string()),
        "deactivated" => Some("deactivated".to_string()),
        _ => None,
    }
}

fn to_device_info(device: DeviceRow) -> DeviceInfo {
    DeviceInfo {
        device_id: device.device_id,
        name: format!("{} {}", device.manufacturer, device.model),
        device_type: device.manufacturer,
        status: device.status,
        last_seen: device.last_seen.map(|dt| dt.to_rfc3339()),
    }
}

/// List all devices with filtering, pagination, and sorting
pub async fn list_devices(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Query(query): Query<DeviceListQuery>,
) -> ApiResult<Json<DeviceListResponse>> {
    require_device_scope(&context, "read")?;

    // Get database pool
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    // Validate pagination parameters
    if query.page < 1 {
        return Err(UaipError::InvalidParameter("page must be >= 1".to_string()).into());
    }
    if query.per_page < 1 || query.per_page > 100 {
        return Err(
            UaipError::InvalidParameter("per_page must be between 1 and 100".to_string()).into(),
        );
    }

    // Validate sort_by field
    let valid_sort_fields = ["id", "device_id", "status", "last_seen", "registered_at"];
    if !valid_sort_fields.contains(&query.sort_by.as_str()) {
        return Err(UaipError::InvalidParameter(format!(
            "sort_by must be one of: {}",
            valid_sort_fields.join(", ")
        ))
        .into());
    }

    // Validate sort_order
    let sort_order = match query.sort_order.to_lowercase().as_str() {
        "asc" => "ASC",
        "desc" => "DESC",
        _ => {
            return Err(UaipError::InvalidParameter(
                "sort_order must be 'asc' or 'desc'".to_string(),
            )
            .into())
        }
    };

    // Build query with filters
    let mut conditions = vec!["tenant_id = $1".to_string()];
    let mut bind_values: Vec<String> = Vec::new();

    if let Some(status) = &query.status {
        conditions.push(format!("status = ${}", conditions.len() + 1));
        bind_values.push(status.clone());
    }

    if let Some(manufacturer) = &query.manufacturer {
        conditions.push(format!("manufacturer = ${}", conditions.len() + 1));
        bind_values.push(manufacturer.clone());
    }

    let where_clause = format!("WHERE {}", conditions.join(" AND "));

    // Calculate offset
    let offset = (query.page - 1) * query.per_page;

    // Build SQL query - Note: Using format! here for ORDER BY is safe since we've validated the values
    let sql_query = format!(
        "SELECT id, device_id, manufacturer, model, status, last_seen
         FROM devices
         {}
         ORDER BY {} {}
         LIMIT ${} OFFSET ${}",
        where_clause,
        query.sort_by,
        sort_order,
        bind_values.len() + 2,
        bind_values.len() + 3
    );

    // Count query
    let count_query = format!("SELECT COUNT(*) as count FROM devices {}", where_clause);

    // Execute count query
    let mut count_query_builder = sqlx::query_scalar::<_, i64>(&count_query);
    count_query_builder = count_query_builder.bind(context.tenant_id);
    for value in &bind_values {
        count_query_builder = count_query_builder.bind(value);
    }
    let total = count_query_builder.fetch_one(db_pool).await.map_err(|e| {
        tracing::error!("Failed to count devices: {}", e);
        UaipError::InternalError("Failed to query devices".to_string())
    })?;

    // Execute main query
    let mut query_builder = sqlx::query_as::<_, DeviceRow>(&sql_query);
    query_builder = query_builder.bind(context.tenant_id);
    for value in &bind_values {
        query_builder = query_builder.bind(value);
    }
    query_builder = query_builder.bind(query.per_page).bind(offset);

    let devices = query_builder.fetch_all(db_pool).await.map_err(|e| {
        tracing::error!("Failed to fetch devices: {}", e);
        UaipError::InternalError("Failed to query devices".to_string())
    })?;

    // Transform to DeviceInfo
    let device_infos: Vec<DeviceInfo> = devices.into_iter().map(to_device_info).collect();

    tracing::debug!(
        "Listed {} devices (total: {}, page: {}, per_page: {})",
        device_infos.len(),
        total,
        query.page,
        query.per_page
    );

    Ok(Json(DeviceListResponse {
        devices: device_infos,
        total: total as usize,
    }))
}

/// Get one device by external device identifier
pub async fn get_device(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(device_id): Path<String>,
) -> ApiResult<Json<DeviceInfo>> {
    require_device_scope(&context, "read")?;

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let device = sqlx::query_as::<_, DeviceRow>(
        "SELECT id, device_id, manufacturer, model, status, last_seen
         FROM devices
         WHERE device_id = $1 AND tenant_id = $2",
    )
    .bind(&device_id)
    .bind(context.tenant_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to fetch device {}: {}", device_id, e);
        UaipError::InternalError("Failed to fetch device".to_string())
    })?
    .ok_or_else(|| UaipError::DeviceNotFound(format!("Device '{}' not found", device_id)))?;

    Ok(Json(to_device_info(device)))
}

/// Update device details (manufacturer/model/status/configuration/metadata)
pub async fn update_device(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(device_id): Path<String>,
    Json(request): Json<DeviceUpdateRequest>,
) -> ApiResult<Json<DeviceInfo>> {
    require_device_scope(&context, "write")?;

    if device_id.trim().is_empty() {
        return Err(UaipError::InvalidParameter("device_id cannot be empty".to_string()).into());
    }

    let DeviceUpdateRequest {
        name,
        device_type,
        manufacturer,
        model,
        firmware_version,
        capabilities,
        metadata,
        configuration,
        status,
    } = request;

    let normalized_status = match status {
        Some(value) => Some(normalize_status(&value).ok_or_else(|| {
            UaipError::InvalidParameter(
                "status must be one of: online, offline, error, maintenance, deactivated"
                    .to_string(),
            )
        })?),
        None => None,
    };

    let mut metadata_patch = serde_json::Map::new();
    if let Some(name) = name {
        metadata_patch.insert("name".to_string(), serde_json::Value::String(name));
    }
    if let Some(device_type) = device_type {
        metadata_patch.insert(
            "device_type".to_string(),
            serde_json::Value::String(device_type),
        );
    }
    if let Some(metadata) = metadata {
        match metadata {
            serde_json::Value::Object(obj) => {
                for (k, v) in obj {
                    metadata_patch.insert(k, v);
                }
            }
            _ => {
                return Err(UaipError::InvalidParameter(
                    "metadata must be a JSON object".to_string(),
                )
                .into())
            }
        }
    }

    let has_updates = manufacturer.is_some()
        || model.is_some()
        || firmware_version.is_some()
        || capabilities.is_some()
        || configuration.is_some()
        || normalized_status.is_some()
        || !metadata_patch.is_empty();

    if !has_updates {
        return Err(UaipError::InvalidParameter("No update fields provided".to_string()).into());
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let mut builder = QueryBuilder::<Postgres>::new("UPDATE devices SET ");
    let mut set = builder.separated(", ");

    if let Some(manufacturer) = manufacturer {
        set.push("manufacturer = ").push_bind(manufacturer);
    }
    if let Some(model) = model {
        set.push("model = ").push_bind(model);
    }
    if let Some(firmware_version) = firmware_version {
        set.push("firmware_version = ").push_bind(firmware_version);
    }
    if let Some(status) = normalized_status {
        set.push("status = ").push_bind(status);
    }
    if let Some(capabilities) = capabilities {
        set.push("capabilities = ")
            .push_bind(serde_json::json!(capabilities));
    }
    if let Some(configuration) = configuration {
        set.push("configuration = ").push_bind(configuration);
    }
    if !metadata_patch.is_empty() {
        set.push("metadata = COALESCE(metadata, '{}'::jsonb) || ")
            .push_bind(serde_json::Value::Object(metadata_patch));
    }

    drop(set);

    builder
        .push(" WHERE device_id = ")
        .push_bind(&device_id)
        .push(" AND tenant_id = ")
        .push_bind(context.tenant_id)
        .push(" RETURNING id, device_id, manufacturer, model, status, last_seen");

    let updated = builder
        .build_query_as::<DeviceRow>()
        .fetch_optional(db_pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to update device {}: {}", device_id, e);
            UaipError::InternalError("Failed to update device".to_string())
        })?
        .ok_or_else(|| UaipError::DeviceNotFound(format!("Device '{}' not found", device_id)))?;

    Ok(Json(to_device_info(updated)))
}

/// Delete a device by external identifier.
pub async fn delete_device(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(device_id): Path<String>,
) -> ApiResult<StatusCode> {
    require_device_scope(&context, "delete")?;

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let result = sqlx::query("DELETE FROM devices WHERE device_id = $1 AND tenant_id = $2")
        .bind(&device_id)
        .bind(context.tenant_id)
        .execute(db_pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to delete device {}: {}", device_id, e);
            UaipError::InternalError("Failed to delete device".to_string())
        })?;

    if result.rows_affected() == 0 {
        return Err(UaipError::DeviceNotFound(format!("Device '{}' not found", device_id)).into());
    }

    Ok(StatusCode::NO_CONTENT)
}

/// Update device configuration payload.
pub async fn update_device_config(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(device_id): Path<String>,
    Json(request): Json<DeviceConfigUpdateRequest>,
) -> ApiResult<Json<DeviceInfo>> {
    require_device_scope(&context, "write")?;

    if request.configuration.is_null() {
        return Err(UaipError::InvalidParameter("configuration cannot be null".to_string()).into());
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let updated = sqlx::query_as::<_, DeviceRow>(
        "UPDATE devices
         SET configuration = $1
         WHERE device_id = $2 AND tenant_id = $3
         RETURNING id, device_id, manufacturer, model, status, last_seen",
    )
    .bind(request.configuration)
    .bind(&device_id)
    .bind(context.tenant_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to update config for device {}: {}", device_id, e);
        UaipError::InternalError("Failed to update device configuration".to_string())
    })?
    .ok_or_else(|| UaipError::DeviceNotFound(format!("Device '{}' not found", device_id)))?;

    Ok(Json(to_device_info(updated)))
}

/// Get current device capabilities.
pub async fn get_device_capabilities(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(device_id): Path<String>,
) -> ApiResult<Json<DeviceCapabilitiesResponse>> {
    require_device_scope(&context, "read")?;

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let capabilities = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT capabilities FROM devices WHERE device_id = $1 AND tenant_id = $2",
    )
    .bind(&device_id)
    .bind(context.tenant_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to fetch capabilities for {}: {}", device_id, e);
        UaipError::InternalError("Failed to fetch capabilities".to_string())
    })?
    .ok_or_else(|| UaipError::DeviceNotFound(format!("Device '{}' not found", device_id)))?;

    Ok(Json(DeviceCapabilitiesResponse {
        device_id,
        capabilities,
    }))
}

/// Get current device status.
pub async fn get_device_status(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(device_id): Path<String>,
) -> ApiResult<Json<DeviceStatusResponse>> {
    require_device_scope(&context, "read")?;

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let row = sqlx::query(
        "SELECT status, last_seen
         FROM devices
         WHERE device_id = $1 AND tenant_id = $2",
    )
    .bind(&device_id)
    .bind(context.tenant_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to fetch status for {}: {}", device_id, e);
        UaipError::InternalError("Failed to fetch device status".to_string())
    })?
    .ok_or_else(|| UaipError::DeviceNotFound(format!("Device '{}' not found", device_id)))?;

    use sqlx::Row;
    let status: String = row.try_get("status").map_err(|e| {
        tracing::error!("Invalid status column type for {}: {}", device_id, e);
        UaipError::InternalError("Invalid device row".to_string())
    })?;
    let last_seen: Option<chrono::DateTime<chrono::Utc>> =
        row.try_get("last_seen").map_err(|e| {
            tracing::error!("Invalid last_seen column type for {}: {}", device_id, e);
            UaipError::InternalError("Invalid device row".to_string())
        })?;

    Ok(Json(DeviceStatusResponse {
        device_id,
        status,
        last_seen: last_seen.map(|dt| dt.to_rfc3339()),
    }))
}

/// Get coarse-grained health for a device.
pub async fn get_device_health(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(device_id): Path<String>,
) -> ApiResult<Json<DeviceHealthResponse>> {
    let status_response = get_device_status(
        State(state),
        Extension(context.clone()),
        Path(device_id.clone()),
    )
    .await?
    .0;
    let status = status_response.status.clone();
    let last_seen_dt = status_response
        .last_seen
        .as_ref()
        .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
        .map(|dt| dt.with_timezone(&chrono::Utc));

    let (health, message) = match status.as_str() {
        "online" => {
            if let Some(last_seen) = last_seen_dt {
                if (chrono::Utc::now() - last_seen).num_minutes() > 5 {
                    (
                        "degraded".to_string(),
                        "Device is online but heartbeat is stale".to_string(),
                    )
                } else {
                    ("healthy".to_string(), "Device is online".to_string())
                }
            } else {
                (
                    "degraded".to_string(),
                    "Device is online but no heartbeat has been recorded".to_string(),
                )
            }
        }
        "maintenance" => (
            "degraded".to_string(),
            "Device is in maintenance mode".to_string(),
        ),
        "offline" => ("unhealthy".to_string(), "Device is offline".to_string()),
        "error" => (
            "unhealthy".to_string(),
            "Device reported an error state".to_string(),
        ),
        "deactivated" => ("unhealthy".to_string(), "Device is deactivated".to_string()),
        _ => (
            "unknown".to_string(),
            "Device status is unknown".to_string(),
        ),
    };

    Ok(Json(DeviceHealthResponse {
        device_id,
        status,
        health,
        last_seen: status_response.last_seen,
        message,
    }))
}

/// Record telemetry data emitted by a device.
pub async fn record_device_telemetry(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(device_id): Path<String>,
    Json(request): Json<TelemetryIngestRequest>,
) -> ApiResult<Json<TelemetryIngestResponse>> {
    if device_id.trim().is_empty() {
        return Err(UaipError::InvalidParameter("device_id cannot be empty".to_string()).into());
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;
    let tenant_id = resolve_public_tenant(Some(&headers));

    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM devices WHERE device_id = $1 AND tenant_id = $2)",
    )
    .bind(&device_id)
    .bind(tenant_id)
    .fetch_one(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to verify telemetry device {}: {}", device_id, e);
        UaipError::InternalError("Failed to record telemetry".to_string())
    })?;

    if !exists {
        return Err(UaipError::DeviceNotFound(format!("Device '{}' not found", device_id)).into());
    }

    let received_at = request
        .timestamp
        .unwrap_or_else(|| chrono::Utc::now().to_rfc3339());
    let payload = serde_json::json!({
        "timestamp": received_at,
        "data": request.data
    });

    sqlx::query(
        "INSERT INTO message_log (
            id, tenant_id, message_id, correlation_id, sender_id, recipient_id,
            action, qos_level, priority, status, payload
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(uuid::Uuid::new_v4())
    .bind(tenant_id)
    .bind(format!("telemetry_{}", uuid::Uuid::new_v4()))
    .bind(uuid::Uuid::new_v4().to_string())
    .bind(&device_id)
    .bind("hub")
    .bind("telemetry")
    .bind(0_i16)
    .bind("normal")
    .bind("received")
    .bind(payload.clone())
    .execute(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to persist telemetry for {}: {}", device_id, e);
        UaipError::InternalError("Failed to record telemetry".to_string())
    })?;

    if let Some(redis_client) = state.redis_client.as_ref() {
        let key = format!("uaip:telemetry:{}:latest", device_id);
        if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
            let _ = conn
                .set_ex::<_, _, ()>(key, payload.to_string(), 3600)
                .await;
        }
    }

    Ok(Json(TelemetryIngestResponse {
        device_id,
        status: "received".to_string(),
        received_at,
    }))
}

/// Fetch latest telemetry points for a device.
pub async fn get_device_telemetry(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(device_id): Path<String>,
    Query(query): Query<TelemetryQuery>,
) -> ApiResult<Json<TelemetryResponse>> {
    require_device_scope(&context, "read")?;

    if query.limit < 1 || query.limit > 500 {
        return Err(
            UaipError::InvalidParameter("limit must be between 1 and 500".to_string()).into(),
        );
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let rows = sqlx::query_as::<_, TelemetryRow>(
        "SELECT created_at, payload
         FROM message_log
         WHERE tenant_id = $1 AND sender_id = $2 AND action = 'telemetry'
         ORDER BY created_at DESC
         LIMIT $3",
    )
    .bind(context.tenant_id)
    .bind(&device_id)
    .bind(query.limit)
    .fetch_all(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to fetch telemetry for {}: {}", device_id, e);
        UaipError::InternalError("Failed to fetch telemetry".to_string())
    })?;

    let mut points: Vec<TelemetryPoint> = rows
        .into_iter()
        .map(|row| {
            let mut timestamp = row.created_at.to_rfc3339();
            let mut data = row.payload.clone();
            if let Some(obj) = row.payload.as_object() {
                if let Some(ts) = obj.get("timestamp").and_then(|v| v.as_str()) {
                    timestamp = ts.to_string();
                }
                if let Some(d) = obj.get("data") {
                    data = d.clone();
                }
            }
            TelemetryPoint {
                timestamp,
                data,
                source: "message_log".to_string(),
            }
        })
        .collect();

    if let Some(redis_client) = state.redis_client.as_ref() {
        let key = format!("uaip:telemetry:{}:latest", device_id);
        if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
            if let Ok(Some(cached)) = conn.get::<_, Option<String>>(&key).await {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(&cached) {
                    let timestamp = value
                        .get("timestamp")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    let data = value.get("data").cloned().unwrap_or(serde_json::json!({}));
                    let duplicate = points
                        .iter()
                        .any(|p| p.timestamp == timestamp && p.data == data);
                    if !duplicate {
                        points.insert(
                            0,
                            TelemetryPoint {
                                timestamp,
                                data,
                                source: "redis".to_string(),
                            },
                        );
                    }
                }
            }
        }
    }

    Ok(Json(TelemetryResponse { device_id, points }))
}

/// Register a new device (initiates 3-step challenge)
pub async fn register_device(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<DeviceRegistrationRequest>,
) -> ApiResult<Json<DeviceRegistrationResponse>> {
    // Validate device_id
    if request.device_id.is_empty() {
        return Err(UaipError::InvalidParameter("device_id cannot be empty".to_string()).into());
    }

    // Validate name
    if request.name.is_empty() {
        return Err(UaipError::InvalidParameter("name cannot be empty".to_string()).into());
    }

    // Get database pool
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;
    let tenant_id = resolve_public_tenant(Some(&headers));

    // Check if device already exists
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM devices WHERE device_id = $1 AND tenant_id = $2",
    )
    .bind(&request.device_id)
    .bind(tenant_id)
    .fetch_one(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to check device existence: {}", e);
        UaipError::InternalError("Failed to check device".to_string())
    })?;

    if existing > 0 {
        return Err(UaipError::InvalidParameter(format!(
            "Device with ID '{}' already exists",
            request.device_id
        ))
        .into());
    }

    // Generate registration challenge
    let challenge = format!("challenge_{}", uuid::Uuid::new_v4());
    let expires_at = chrono::Utc::now() + chrono::Duration::minutes(5);

    {
        let mut pending = PENDING_DEVICE_REGISTRATIONS.write().await;
        // Opportunistic cleanup to avoid unbounded growth.
        pending.retain(|_, reg| reg.expires_at > chrono::Utc::now());
        pending.insert(
            challenge.clone(),
            PendingDeviceRegistration {
                request: request.clone(),
                tenant_id,
                expires_at,
            },
        );
    }

    tracing::info!(
        "Device registration challenge created: {} ({})",
        request.device_id,
        request.name
    );

    Ok(Json(DeviceRegistrationResponse {
        device_id: request.device_id,
        challenge,
        expires_at: expires_at.to_rfc3339(),
    }))
}

/// Complete device registration (Step 3 of challenge-response flow)
pub async fn complete_device_registration(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CompleteRegistrationRequest>,
) -> ApiResult<Json<CompleteRegistrationResponse>> {
    if request.device_id.trim().is_empty() {
        return Err(UaipError::InvalidParameter("device_id cannot be empty".to_string()).into());
    }
    if request.challenge.trim().is_empty() {
        return Err(UaipError::InvalidParameter("challenge cannot be empty".to_string()).into());
    }
    if request.signature.trim().is_empty() {
        return Err(UaipError::InvalidParameter("signature cannot be empty".to_string()).into());
    }
    if request.certificate_pem.trim().is_empty() {
        return Err(
            UaipError::InvalidParameter("certificate_pem cannot be empty".to_string()).into(),
        );
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let pending = {
        let mut registrations = PENDING_DEVICE_REGISTRATIONS.write().await;
        registrations.remove(&request.challenge).ok_or_else(|| {
            UaipError::InvalidParameter("Challenge not found or expired".to_string())
        })?
    };

    if pending.expires_at < chrono::Utc::now() {
        return Err(UaipError::InvalidParameter("Challenge has expired".to_string()).into());
    }

    if pending.request.device_id != request.device_id {
        return Err(UaipError::InvalidParameter("Device ID mismatch".to_string()).into());
    }

    let cert_validator = CertificateValidator::new();
    let cert_info = cert_validator.parse_certificate(&request.certificate_pem)?;
    cert_validator.validate(&cert_info)?;

    let signature = base64::engine::general_purpose::STANDARD
        .decode(request.signature.as_bytes())
        .map_err(|e| UaipError::InvalidParameter(format!("Invalid signature encoding: {}", e)))?;

    let verified =
        cert_validator.verify_challenge(&cert_info, request.challenge.as_bytes(), &signature)?;
    if !verified {
        return Err(UaipError::AuthenticationFailed(
            "Challenge signature verification failed".to_string(),
        )
        .into());
    }

    let device_uuid = uuid::Uuid::new_v4();
    let mac_address = format!(
        "00:00:00:{:02x}:{:02x}:{:02x}",
        device_uuid.as_bytes()[0],
        device_uuid.as_bytes()[1],
        device_uuid.as_bytes()[2]
    );

    let manufacturer = pending.request.manufacturer.as_deref().unwrap_or("Unknown");
    let model = pending.request.model.as_deref().unwrap_or("Unknown");

    sqlx::query(
        "INSERT INTO devices (id, tenant_id, device_id, mac_address, manufacturer, model, firmware_version, status, capabilities, metadata)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(device_uuid)
    .bind(pending.tenant_id)
    .bind(&pending.request.device_id)
    .bind(&mac_address)
    .bind(manufacturer)
    .bind(model)
    .bind("1.0.0")
    .bind("offline")
    .bind(serde_json::to_value(&pending.request.capabilities).unwrap_or(serde_json::json!([])))
    .bind(serde_json::json!({
        "name": pending.request.name,
        "device_type": pending.request.device_type,
        "certificate_fingerprint": cert_info.fingerprint,
        "registered_via": "challenge_response"
    }))
    .execute(db_pool)
    .await
    .map_err(|e| {
        tracing::error!(
            "Failed to complete registration for {}: {}",
            pending.request.device_id,
            e
        );
        UaipError::InternalError("Failed to register device".to_string())
    })?;

    tracing::info!(
        "Device registration completed: {}",
        pending.request.device_id
    );

    Ok(Json(CompleteRegistrationResponse {
        device_id: pending.request.device_id,
        status: "registered".to_string(),
        registered_at: chrono::Utc::now().to_rfc3339(),
    }))
}

/// Send command to a device
pub async fn send_command(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(device_id): Path<String>,
    Json(request): Json<CommandRequest>,
) -> ApiResult<Json<CommandResponse>> {
    require_device_scope(&context, "execute")?;

    // Validate device_id
    if device_id.is_empty() {
        return Err(UaipError::InvalidParameter("device_id cannot be empty".to_string()).into());
    }

    // Validate action
    if request.action.is_empty() {
        return Err(UaipError::InvalidParameter("action cannot be empty".to_string()).into());
    }

    // Get database pool
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    // Verify device exists and get its UUID
    let device_uuid: Option<sqlx::types::Uuid> =
        sqlx::query_scalar("SELECT id FROM devices WHERE device_id = $1 AND tenant_id = $2")
            .bind(&device_id)
            .bind(context.tenant_id)
            .fetch_optional(db_pool)
            .await
            .map_err(|e| {
                tracing::error!("Failed to query device: {}", e);
                UaipError::InternalError("Failed to verify device".to_string())
            })?;

    let _device_uuid = device_uuid
        .ok_or_else(|| UaipError::DeviceNotFound(format!("Device '{}' not found", device_id)))?;

    // Determine priority
    let priority = request.priority.as_deref().unwrap_or("normal");
    let priority_level = match priority {
        "low" => "low",
        "normal" => "normal",
        "high" => "high",
        "critical" => "critical",
        _ => "normal",
    };

    // Create message in message_log table
    let message_id = format!("msg_{}", uuid::Uuid::new_v4());
    let correlation_id = uuid::Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO message_log (
            id, tenant_id, message_id, correlation_id, sender_id, recipient_id,
            action, qos_level, priority, status, payload
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(uuid::Uuid::new_v4())
    .bind(context.tenant_id)
    .bind(&message_id)
    .bind(&correlation_id)
    .bind("hub") // sender is the hub
    .bind(&device_id) // recipient is the device
    .bind(&request.action)
    .bind(1_i16) // QoS level 1 (at least once)
    .bind(priority_level)
    .bind("pending")
    .bind(request.parameters.unwrap_or(serde_json::json!({})))
    .execute(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to create message: {}", e);
        UaipError::InternalError("Failed to queue command".to_string())
    })?;

    tracing::info!(
        "Command queued: {} for device {} (message_id: {})",
        request.action,
        device_id,
        message_id
    );

    Ok(Json(CommandResponse {
        message_id,
        status: "queued".to_string(),
        queued_at: chrono::Utc::now().to_rfc3339(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_context() -> Extension<RequestContext> {
        Extension(RequestContext {
            subject_id: "test-user".to_string(),
            client_id: "test-client".to_string(),
            entity_type: "user".to_string(),
            tenant_id: default_tenant_id(),
            scopes: vec!["admin".to_string()],
        })
    }

    #[tokio::test]
    async fn test_list_devices_no_database() {
        let state = Arc::new(AppState::new());
        let query = DeviceListQuery {
            status: None,
            manufacturer: None,
            page: 1,
            per_page: 50,
            sort_by: "registered_at".to_string(),
            sort_order: "desc".to_string(),
        };

        let result = list_devices(State(state), test_context(), Query(query)).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_register_device_empty_id() {
        let state = Arc::new(AppState::new());
        let request = DeviceRegistrationRequest {
            device_id: "".to_string(),
            device_type: "sensor".to_string(),
            name: "Test".to_string(),
            manufacturer: None,
            model: None,
            capabilities: vec![],
        };

        let result = register_device(State(state), HeaderMap::new(), Json(request)).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_get_device_no_database() {
        let state = Arc::new(AppState::new());
        let result = get_device(State(state), test_context(), Path("device-001".to_string())).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_complete_registration_empty_challenge() {
        let state = Arc::new(AppState::new());
        let request = CompleteRegistrationRequest {
            device_id: "device-001".to_string(),
            challenge: "".to_string(),
            signature: "sig".to_string(),
            certificate_pem: "-----BEGIN CERTIFICATE-----\nabc\n-----END CERTIFICATE-----"
                .to_string(),
        };

        let result = complete_device_registration(State(state), Json(request)).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_update_device_invalid_status() {
        let state = Arc::new(AppState::new());
        let request = DeviceUpdateRequest {
            name: None,
            device_type: None,
            manufacturer: None,
            model: None,
            firmware_version: None,
            capabilities: None,
            metadata: None,
            configuration: None,
            status: Some("invalid-status".to_string()),
        };

        let result = update_device(
            State(state),
            test_context(),
            Path("device-001".to_string()),
            Json(request),
        )
        .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_update_device_no_fields() {
        let state = Arc::new(AppState::new());
        let request = DeviceUpdateRequest {
            name: None,
            device_type: None,
            manufacturer: None,
            model: None,
            firmware_version: None,
            capabilities: None,
            metadata: None,
            configuration: None,
            status: None,
        };

        let result = update_device(
            State(state),
            test_context(),
            Path("device-001".to_string()),
            Json(request),
        )
        .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_delete_device_no_database() {
        let state = Arc::new(AppState::new());
        let result =
            delete_device(State(state), test_context(), Path("device-001".to_string())).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_get_device_health_no_database() {
        let state = Arc::new(AppState::new());
        let result =
            get_device_health(State(state), test_context(), Path("device-001".to_string())).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_update_device_config_null() {
        let state = Arc::new(AppState::new());
        let request = DeviceConfigUpdateRequest {
            configuration: serde_json::Value::Null,
        };

        let result = update_device_config(
            State(state),
            test_context(),
            Path("device-001".to_string()),
            Json(request),
        )
        .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_get_device_telemetry_invalid_limit() {
        let state = Arc::new(AppState::new());
        let query = TelemetryQuery { limit: 0 };

        let result = get_device_telemetry(
            State(state),
            test_context(),
            Path("device-001".to_string()),
            Query(query),
        )
        .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_record_device_telemetry_no_database() {
        let state = Arc::new(AppState::new());
        let request = TelemetryIngestRequest {
            data: serde_json::json!({"temperature": 22.1}),
            timestamp: None,
        };

        let result = record_device_telemetry(
            State(state),
            HeaderMap::new(),
            Path("device-001".to_string()),
            Json(request),
        )
        .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_send_command_empty_action() {
        let state = Arc::new(AppState::new());
        let request = CommandRequest {
            action: "".to_string(),
            parameters: None,
            priority: None,
        };

        let result = send_command(
            State(state),
            test_context(),
            Path("device-001".to_string()),
            Json(request),
        )
        .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_device_list_query_defaults() {
        let query = DeviceListQuery {
            status: None,
            manufacturer: None,
            page: default_page(),
            per_page: default_per_page(),
            sort_by: default_sort_by(),
            sort_order: default_sort_order(),
        };

        assert_eq!(query.page, 1);
        assert_eq!(query.per_page, 50);
        assert_eq!(query.sort_by, "registered_at");
        assert_eq!(query.sort_order, "desc");
    }

    #[test]
    fn test_normalize_status() {
        assert_eq!(normalize_status("ONLINE").as_deref(), Some("online"));
        assert_eq!(normalize_status("offline").as_deref(), Some("offline"));
        assert!(normalize_status("bad-status").is_none());
    }

    #[test]
    fn test_default_telemetry_limit() {
        assert_eq!(default_telemetry_limit(), 50);
    }
}
