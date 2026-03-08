//! Protocol Adapters Management Handlers.

use axum::{
    extract::{Path, State},
    Extension, Json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use uaip_adapters::{
    http::HttpAuth,
    managed::{
        AdapterCapability, AdapterHealthSnapshot, AdapterKind, AdapterOperationKind, AdapterStatus,
        AdapterTestResult,
    },
    opcua::{OpcValue, SecurityMode, SecurityPolicy},
    webrtc::{DataChannelConfig, IceServer, WebRtcConfig},
};
use uuid::Uuid;

use crate::{
    adapter_management::{
        create_instance, delete_instance, execute_operation, get_instance, get_operation_run,
        list_instances, list_operation_runs, refresh_health, set_instance_status, test_instance,
        update_instance, AdapterDriverRegistry, AdapterInstanceUpsert, AdapterInstanceView,
        AdapterOperationRunView, ExecuteAdapterOperation,
    },
    api::rest::{ApiResult, AppState},
    request_context::RequestContext,
};

fn require_adapter_read(context: &RequestContext) -> Result<(), uaip_core::error::UaipError> {
    context.require_scope("adapter", "read")
}

fn require_adapter_write(context: &RequestContext) -> Result<(), uaip_core::error::UaipError> {
    context.require_scope("adapter", "write")
}

fn require_adapter_execute(context: &RequestContext) -> Result<(), uaip_core::error::UaipError> {
    context.require_scope("adapter", "execute")
}

fn db_pool(state: &Arc<AppState>) -> Result<&sqlx::PgPool, uaip_core::error::UaipError> {
    state.db_pool.as_ref().ok_or_else(|| {
        uaip_core::error::UaipError::InternalError("Database not configured".to_string())
    })
}

#[derive(Debug, Serialize)]
pub struct AdapterListResponse {
    pub adapters: Vec<AdapterInstanceView>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct AdapterCatalogResponse {
    pub adapters: Vec<AdapterCatalogEntry>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct AdapterOperationRunListResponse {
    pub runs: Vec<AdapterOperationRunView>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct AdapterCatalogEntry {
    pub kind: AdapterKind,
    pub capabilities: Vec<AdapterCapability>,
}

#[derive(Debug, Serialize)]
pub struct DeleteResponse {
    pub success: bool,
}

pub async fn list_adapters(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<AdapterListResponse>> {
    require_adapter_read(&context)?;
    let adapters = list_instances(db_pool(&state)?, context.tenant_id).await?;
    Ok(Json(AdapterListResponse {
        total: adapters.len(),
        adapters,
    }))
}

pub async fn create_adapter(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<AdapterInstanceUpsert>,
) -> ApiResult<Json<AdapterInstanceView>> {
    require_adapter_write(&context)?;
    let adapter = create_instance(db_pool(&state)?, context.tenant_id, request).await?;
    Ok(Json(adapter))
}

pub async fn get_adapter(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AdapterInstanceView>> {
    require_adapter_read(&context)?;
    Ok(Json(
        get_instance(db_pool(&state)?, context.tenant_id, id).await?,
    ))
}

pub async fn update_adapter(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(id): Path<Uuid>,
    Json(request): Json<AdapterInstanceUpsert>,
) -> ApiResult<Json<AdapterInstanceView>> {
    require_adapter_write(&context)?;
    Ok(Json(
        update_instance(db_pool(&state)?, context.tenant_id, id, request).await?,
    ))
}

pub async fn delete_adapter(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DeleteResponse>> {
    require_adapter_write(&context)?;
    delete_instance(db_pool(&state)?, context.tenant_id, id).await?;
    Ok(Json(DeleteResponse { success: true }))
}

pub async fn test_adapter(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AdapterTestResult>> {
    require_adapter_execute(&context)?;
    Ok(Json(
        test_instance(db_pool(&state)?, context.tenant_id, id).await?,
    ))
}

pub async fn activate_adapter(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AdapterInstanceView>> {
    require_adapter_write(&context)?;
    Ok(Json(
        set_instance_status(
            db_pool(&state)?,
            context.tenant_id,
            id,
            AdapterStatus::Active,
        )
        .await?,
    ))
}

pub async fn deactivate_adapter(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AdapterInstanceView>> {
    require_adapter_write(&context)?;
    Ok(Json(
        set_instance_status(
            db_pool(&state)?,
            context.tenant_id,
            id,
            AdapterStatus::Inactive,
        )
        .await?,
    ))
}

pub async fn get_adapter_health(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AdapterHealthSnapshot>> {
    require_adapter_read(&context)?;
    Ok(Json(
        refresh_health(db_pool(&state)?, context.tenant_id, id).await?,
    ))
}

pub async fn run_adapter_operation(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(id): Path<Uuid>,
    Json(request): Json<ExecuteAdapterOperation>,
) -> ApiResult<Json<AdapterOperationRunView>> {
    require_adapter_execute(&context)?;
    Ok(Json(
        execute_operation(db_pool(&state)?, context.tenant_id, id, request).await?,
    ))
}

pub async fn list_adapter_operation_runs(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AdapterOperationRunListResponse>> {
    require_adapter_read(&context)?;
    let runs = list_operation_runs(db_pool(&state)?, context.tenant_id, id).await?;
    Ok(Json(AdapterOperationRunListResponse {
        total: runs.len(),
        runs,
    }))
}

pub async fn get_adapter_operation_run(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path((id, run_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<AdapterOperationRunView>> {
    require_adapter_read(&context)?;
    Ok(Json(
        get_operation_run(db_pool(&state)?, context.tenant_id, id, run_id).await?,
    ))
}

pub async fn list_adapter_catalog(
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<AdapterCatalogResponse>> {
    require_adapter_read(&context)?;
    let registry = AdapterDriverRegistry::new();
    let kinds = [
        AdapterKind::Http,
        AdapterKind::Websocket,
        AdapterKind::Mqtt,
        AdapterKind::Modbus,
        AdapterKind::Opcua,
        AdapterKind::Webrtc,
        AdapterKind::Kafka,
        AdapterKind::Amqp,
        AdapterKind::Grpc,
        AdapterKind::Coap,
        AdapterKind::Bacnet,
        AdapterKind::Can,
    ];

    let adapters = kinds
        .iter()
        .map(|kind| {
            let driver = registry.driver(*kind).expect("driver registered");
            AdapterCatalogEntry {
                kind: *kind,
                capabilities: driver.capabilities(),
            }
        })
        .collect::<Vec<_>>();

    Ok(Json(AdapterCatalogResponse {
        total: adapters.len(),
        adapters,
    }))
}

#[derive(Debug, Serialize)]
pub struct AdapterTestResponse {
    pub success: bool,
    pub message: String,
    pub details: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct HttpTestRequest {
    pub base_url: String,
    pub timeout_seconds: Option<u64>,
    pub headers: Option<std::collections::HashMap<String, String>>,
    pub auth: Option<HttpAuth>,
    pub verify_tls: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ModbusTestRequest {
    pub server_address: String,
    pub unit_id: Option<u8>,
    pub connection_timeout: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct ModbusReadRequest {
    pub server_address: String,
    pub unit_id: Option<u8>,
    pub address: u16,
    pub count: u16,
}

#[derive(Debug, Serialize)]
pub struct ModbusReadResponse {
    pub values: Vec<u16>,
}

#[derive(Debug, Deserialize)]
pub struct OpcUaTestRequest {
    pub endpoint_url: String,
    pub security_mode: Option<SecurityMode>,
    pub security_policy: Option<SecurityPolicy>,
    pub username: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct OpcUaReadRequest {
    pub endpoint_url: String,
    pub node_id: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct OpcUaReadResponse {
    pub node_id: String,
    pub value: OpcValue,
    pub source_timestamp: Option<chrono::DateTime<chrono::Utc>>,
    pub server_timestamp: Option<chrono::DateTime<chrono::Utc>>,
    pub status_code: u32,
}

#[derive(Debug, Deserialize)]
pub struct WebRtcOfferRequest {
    pub ice_servers: Option<Vec<IceServer>>,
    pub enable_audio: Option<bool>,
    pub enable_video: Option<bool>,
    pub enable_data_channels: Option<bool>,
    pub data_channels: Option<Vec<DataChannelConfig>>,
}

#[derive(Debug, Serialize)]
pub struct WebRtcOfferResponse {
    pub sdp_type: String,
    pub sdp: String,
}

#[derive(Debug, Deserialize)]
pub struct MqttTestRequest {
    pub host: String,
    pub port: Option<u16>,
    pub client_id: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub keep_alive: Option<u64>,
    pub clean_session: Option<bool>,
    pub max_packet_size: Option<usize>,
    pub connection_timeout: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct MqttPublishRequest {
    pub host: String,
    pub port: Option<u16>,
    pub client_id: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub keep_alive: Option<u64>,
    pub clean_session: Option<bool>,
    pub max_packet_size: Option<usize>,
    pub connection_timeout: Option<u64>,
    pub topic: String,
    #[serde(default)]
    pub payload: Value,
    pub qos: Option<usize>,
    pub retain: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct MqttSubscribeTestRequest {
    pub host: String,
    pub port: Option<u16>,
    pub client_id: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub keep_alive: Option<u64>,
    pub clean_session: Option<bool>,
    pub max_packet_size: Option<usize>,
    pub connection_timeout: Option<u64>,
    pub topic: String,
}

#[derive(Debug, Deserialize)]
pub struct WebSocketTestRequest {
    pub url: String,
    pub reconnect_delay_ms: Option<u64>,
    pub max_reconnect_attempts: Option<u32>,
    pub ping_interval_seconds: Option<u64>,
    pub pong_timeout_seconds: Option<u64>,
    pub message_buffer_size: Option<usize>,
    pub verify_tls: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct WebSocketSendMessageRequest {
    pub url: String,
    pub reconnect_delay_ms: Option<u64>,
    pub max_reconnect_attempts: Option<u32>,
    pub ping_interval_seconds: Option<u64>,
    pub pong_timeout_seconds: Option<u64>,
    pub message_buffer_size: Option<usize>,
    pub verify_tls: Option<bool>,
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct GrpcTestRequest {
    pub endpoint: String,
    pub use_tls: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct GrpcUnaryRequest {
    pub endpoint: String,
    pub use_tls: Option<bool>,
    pub service: String,
    pub method: String,
    #[serde(default)]
    pub payload: Value,
}

#[derive(Debug, Deserialize)]
pub struct CoapTestRequest {
    pub host: String,
    pub port: Option<u16>,
    pub use_dtls: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CoapRequestBody {
    pub host: String,
    pub port: Option<u16>,
    pub use_dtls: Option<bool>,
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub payload: Value,
}

#[derive(Debug, Deserialize)]
pub struct BacnetTestRequest {
    pub host: String,
    pub port: Option<u16>,
    pub device_id: Option<u32>,
    pub network_number: Option<u16>,
}

#[derive(Debug, Deserialize)]
pub struct BacnetReadPropertyRequest {
    pub host: String,
    pub port: Option<u16>,
    pub device_id: Option<u32>,
    pub network_number: Option<u16>,
    pub object_type: String,
    pub object_instance: u32,
    pub property: String,
}

#[derive(Debug, Deserialize)]
pub struct BacnetWritePropertyRequest {
    pub host: String,
    pub port: Option<u16>,
    pub device_id: Option<u32>,
    pub network_number: Option<u16>,
    pub object_type: String,
    pub object_instance: u32,
    pub property: String,
    #[serde(default)]
    pub value: Value,
}

#[derive(Debug, Deserialize)]
pub struct CanTestRequest {
    pub gateway_address: String,
    pub bus: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CanReadFrameRequest {
    pub gateway_address: String,
    pub bus: Option<String>,
    pub frame_id: u32,
}

#[derive(Debug, Deserialize)]
pub struct CanWriteFrameRequest {
    pub gateway_address: String,
    pub bus: Option<String>,
    pub frame_id: u32,
    #[serde(default)]
    pub data: Vec<u8>,
}

#[derive(Debug, Deserialize)]
pub struct KafkaTestRequest {
    pub brokers: Vec<String>,
    pub client_id: Option<String>,
    pub connect_timeout_seconds: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct KafkaPublishRequest {
    pub brokers: Vec<String>,
    pub client_id: Option<String>,
    pub connect_timeout_seconds: Option<u64>,
    pub topic: String,
    #[serde(default)]
    pub payload: Value,
}

#[derive(Debug, Deserialize)]
pub struct KafkaConsumeTestRequest {
    pub brokers: Vec<String>,
    pub client_id: Option<String>,
    pub connect_timeout_seconds: Option<u64>,
    pub topic: String,
}

#[derive(Debug, Deserialize)]
pub struct KafkaFetchMetadataRequest {
    pub brokers: Vec<String>,
    pub client_id: Option<String>,
    pub connect_timeout_seconds: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct AmqpTestRequest {
    pub host: String,
    pub port: Option<u16>,
    pub virtual_host: Option<String>,
    pub exchange: Option<String>,
    pub connect_timeout_seconds: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct AmqpPublishRequest {
    pub host: String,
    pub port: Option<u16>,
    pub virtual_host: Option<String>,
    pub exchange: Option<String>,
    pub connect_timeout_seconds: Option<u64>,
    pub routing_key: String,
    #[serde(default)]
    pub payload: Value,
}

#[derive(Debug, Deserialize)]
pub struct AmqpQueueRequest {
    pub host: String,
    pub port: Option<u16>,
    pub virtual_host: Option<String>,
    pub exchange: Option<String>,
    pub connect_timeout_seconds: Option<u64>,
    pub queue: String,
}

#[derive(Debug, Serialize)]
pub struct GenericAdapterOperationResponse {
    pub result: Value,
}

fn mqtt_public_config(
    host: String,
    port: Option<u16>,
    client_id: Option<String>,
    keep_alive: Option<u64>,
    clean_session: Option<bool>,
    max_packet_size: Option<usize>,
    connection_timeout: Option<u64>,
) -> Value {
    serde_json::json!({
        "host": host,
        "port": port.unwrap_or(1883),
        "client_id": client_id.unwrap_or_else(|| format!("uaip-mqtt-{}", Uuid::new_v4())),
        "username": Value::Null,
        "password": Value::Null,
        "keep_alive": keep_alive.unwrap_or(60),
        "clean_session": clean_session.unwrap_or(true),
        "max_packet_size": max_packet_size.unwrap_or(256 * 1024),
        "connection_timeout": connection_timeout.unwrap_or(10)
    })
}

fn mqtt_secret_config(username: Option<String>, password: Option<String>) -> Value {
    serde_json::json!({
        "username": username,
        "password": password
    })
}

fn websocket_public_config(
    url: String,
    reconnect_delay_ms: Option<u64>,
    max_reconnect_attempts: Option<u32>,
    ping_interval_seconds: Option<u64>,
    pong_timeout_seconds: Option<u64>,
    message_buffer_size: Option<usize>,
    verify_tls: Option<bool>,
) -> Value {
    serde_json::json!({
        "url": url,
        "reconnect_delay_ms": reconnect_delay_ms.unwrap_or(5000),
        "max_reconnect_attempts": max_reconnect_attempts.unwrap_or(0),
        "ping_interval_seconds": ping_interval_seconds.unwrap_or(30),
        "pong_timeout_seconds": pong_timeout_seconds.unwrap_or(10),
        "message_buffer_size": message_buffer_size.unwrap_or(100),
        "verify_tls": verify_tls.unwrap_or(true)
    })
}

fn kafka_public_config(
    brokers: Vec<String>,
    client_id: Option<String>,
    connect_timeout_seconds: Option<u64>,
) -> Value {
    serde_json::json!({
        "brokers": brokers,
        "client_id": client_id.unwrap_or_else(|| format!("uaip-kafka-{}", Uuid::new_v4())),
        "connect_timeout_seconds": connect_timeout_seconds.unwrap_or(5)
    })
}

fn amqp_public_config(
    host: String,
    port: Option<u16>,
    virtual_host: Option<String>,
    exchange: Option<String>,
    connect_timeout_seconds: Option<u64>,
) -> Value {
    serde_json::json!({
        "host": host,
        "port": port.unwrap_or(5672),
        "virtual_host": virtual_host.unwrap_or_else(|| "/".to_string()),
        "exchange": exchange.unwrap_or_else(|| "uaip".to_string()),
        "connect_timeout_seconds": connect_timeout_seconds.unwrap_or(5)
    })
}

async fn legacy_test(
    kind: AdapterKind,
    config_public: Value,
    config_secret: Value,
) -> ApiResult<Json<AdapterTestResponse>> {
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(kind)?;
    let result = driver
        .test_connection(&config_public, &config_secret)
        .await?;
    Ok(Json(AdapterTestResponse {
        success: result.success,
        message: result.message,
        details: Some(result.details),
    }))
}

pub async fn test_http_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<HttpTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Http,
        serde_json::json!({
            "base_url": request.base_url,
            "timeout_seconds": request.timeout_seconds.unwrap_or(10),
            "max_retries": 1,
            "retry_delay_ms": 1000,
            "default_headers": request.headers.unwrap_or_default(),
            "verify_tls": request.verify_tls.unwrap_or(true),
            "pool_max_idle_per_host": 10
        }),
        serde_json::json!({ "auth": request.auth }),
    )
    .await
}

pub async fn test_modbus_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<ModbusTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Modbus,
        serde_json::json!({
            "server_address": request.server_address,
            "unit_id": request.unit_id.unwrap_or(1),
            "connection_timeout": request.connection_timeout.unwrap_or(10),
            "read_timeout": 5,
            "write_timeout": 5,
            "max_retries": 1,
            "retry_delay_ms": 1000
        }),
        Value::Null,
    )
    .await
}

pub async fn read_modbus_registers(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<ModbusReadRequest>,
) -> ApiResult<Json<ModbusReadResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Modbus)?;
    let response = driver
        .execute(
            &serde_json::json!({
                "server_address": request.server_address,
                "unit_id": request.unit_id.unwrap_or(1),
                "connection_timeout": 10,
                "read_timeout": 5,
                "write_timeout": 5,
                "max_retries": 3,
                "retry_delay_ms": 1000
            }),
            &Value::Null,
            AdapterOperationKind::ReadRegisters,
            serde_json::json!({
                "address": request.address,
                "count": request.count
            }),
        )
        .await?;
    let values = response
        .get("values")
        .cloned()
        .ok_or_else(|| uaip_core::error::UaipError::InvalidMessage("Missing values".to_string()))?;
    Ok(Json(ModbusReadResponse {
        values: serde_json::from_value(values).map_err(uaip_core::error::UaipError::from)?,
    }))
}

pub async fn test_opcua_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<OpcUaTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Opcua,
        serde_json::json!({
            "endpoint_url": request.endpoint_url,
            "application_name": "UAIP Hub",
            "application_uri": "urn:uaip:hub",
            "security_mode": request.security_mode.unwrap_or(SecurityMode::None),
            "security_policy": request.security_policy.unwrap_or(SecurityPolicy::None),
            "connection_timeout": 10,
            "session_timeout": 60,
            "request_timeout": 5,
            "max_retries": 1,
            "retry_delay_ms": 1000
        }),
        serde_json::json!({
            "username": request.username,
            "password": request.password
        }),
    )
    .await
}

pub async fn read_opcua_node(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<OpcUaReadRequest>,
) -> ApiResult<Json<OpcUaReadResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Opcua)?;
    let response = driver
        .execute(
            &serde_json::json!({
                "endpoint_url": request.endpoint_url,
                "application_name": "UAIP Hub",
                "application_uri": "urn:uaip:hub",
                "security_mode": SecurityMode::None,
                "security_policy": SecurityPolicy::None,
                "connection_timeout": 10,
                "session_timeout": 60,
                "request_timeout": 5,
                "max_retries": 3,
                "retry_delay_ms": 1000
            }),
            &serde_json::json!({
                "username": request.username,
                "password": request.password
            }),
            AdapterOperationKind::ReadNode,
            serde_json::json!({ "node_id": request.node_id }),
        )
        .await?;
    Ok(Json(OpcUaReadResponse {
        node_id: request.node_id,
        value: serde_json::from_value(response.get("value").cloned().unwrap_or(Value::Null))
            .map_err(uaip_core::error::UaipError::from)?,
        source_timestamp: serde_json::from_value(
            response
                .get("source_timestamp")
                .cloned()
                .unwrap_or(Value::Null),
        )
        .map_err(uaip_core::error::UaipError::from)?,
        server_timestamp: serde_json::from_value(
            response
                .get("server_timestamp")
                .cloned()
                .unwrap_or(Value::Null),
        )
        .map_err(uaip_core::error::UaipError::from)?,
        status_code: serde_json::from_value(
            response
                .get("status_code")
                .cloned()
                .unwrap_or_else(|| Value::from(0)),
        )
        .map_err(uaip_core::error::UaipError::from)?,
    }))
}

pub async fn create_webrtc_offer(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<WebRtcOfferRequest>,
) -> ApiResult<Json<WebRtcOfferResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Webrtc)?;
    let response = driver
        .execute(
            &serde_json::to_value(WebRtcConfig {
                ice_servers: request.ice_servers.unwrap_or_else(IceServer::google_stun),
                enable_audio: request.enable_audio.unwrap_or(false),
                enable_video: request.enable_video.unwrap_or(false),
                enable_data_channels: request.enable_data_channels.unwrap_or(true),
                data_channels: request.data_channels.unwrap_or_default(),
                connection_timeout: 30,
            })
            .map_err(uaip_core::error::UaipError::from)?,
            &Value::Null,
            AdapterOperationKind::CreateOffer,
            Value::Null,
        )
        .await?;
    Ok(Json(WebRtcOfferResponse {
        sdp_type: response
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("offer")
            .to_string(),
        sdp: response
            .get("sdp")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
    }))
}

pub async fn test_mqtt_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<MqttTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Mqtt,
        mqtt_public_config(
            request.host,
            request.port,
            request.client_id,
            request.keep_alive,
            request.clean_session,
            request.max_packet_size,
            request.connection_timeout,
        ),
        mqtt_secret_config(request.username, request.password),
    )
    .await
}

pub async fn mqtt_publish(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<MqttPublishRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Mqtt)?;
    let response = driver
        .execute(
            &mqtt_public_config(
                request.host,
                request.port,
                request.client_id,
                request.keep_alive,
                request.clean_session,
                request.max_packet_size,
                request.connection_timeout,
            ),
            &mqtt_secret_config(request.username, request.password),
            AdapterOperationKind::Publish,
            serde_json::json!({
                "topic": request.topic,
                "payload": request.payload,
                "qos": request.qos.unwrap_or(0),
                "retain": request.retain.unwrap_or(false)
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn mqtt_subscribe_test(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<MqttSubscribeTestRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Mqtt)?;
    let response = driver
        .execute(
            &mqtt_public_config(
                request.host,
                request.port,
                request.client_id,
                request.keep_alive,
                request.clean_session,
                request.max_packet_size,
                request.connection_timeout,
            ),
            &mqtt_secret_config(request.username, request.password),
            AdapterOperationKind::SubscribeTest,
            serde_json::json!({
                "topic": request.topic,
                "payload": Value::Null,
                "qos": 0,
                "retain": false
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn test_websocket_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<WebSocketTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Websocket,
        websocket_public_config(
            request.url,
            request.reconnect_delay_ms,
            request.max_reconnect_attempts,
            request.ping_interval_seconds,
            request.pong_timeout_seconds,
            request.message_buffer_size,
            request.verify_tls,
        ),
        Value::Null,
    )
    .await
}

pub async fn websocket_send_message(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<WebSocketSendMessageRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Websocket)?;
    let response = driver
        .execute(
            &websocket_public_config(
                request.url,
                request.reconnect_delay_ms,
                request.max_reconnect_attempts,
                request.ping_interval_seconds,
                request.pong_timeout_seconds,
                request.message_buffer_size,
                request.verify_tls,
            ),
            &Value::Null,
            AdapterOperationKind::SendMessage,
            serde_json::json!({
                "text": request.text
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn test_grpc_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<GrpcTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Grpc,
        serde_json::json!({
            "endpoint": request.endpoint,
            "use_tls": request.use_tls.unwrap_or(false),
            "connect_timeout_seconds": 5
        }),
        Value::Null,
    )
    .await
}

pub async fn grpc_unary_call(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<GrpcUnaryRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Grpc)?;
    let response = driver
        .execute(
            &serde_json::json!({
                "endpoint": request.endpoint,
                "use_tls": request.use_tls.unwrap_or(false),
                "connect_timeout_seconds": 5
            }),
            &Value::Null,
            AdapterOperationKind::UnaryCall,
            serde_json::json!({
                "service": request.service,
                "method": request.method,
                "payload": request.payload
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn test_coap_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CoapTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Coap,
        serde_json::json!({
            "host": request.host,
            "port": request.port.unwrap_or(5683),
            "use_dtls": request.use_dtls.unwrap_or(false),
            "connect_timeout_seconds": 5
        }),
        Value::Null,
    )
    .await
}

pub async fn coap_request(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CoapRequestBody>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Coap)?;
    let response = driver
        .execute(
            &serde_json::json!({
                "host": request.host,
                "port": request.port.unwrap_or(5683),
                "use_dtls": request.use_dtls.unwrap_or(false),
                "connect_timeout_seconds": 5
            }),
            &Value::Null,
            AdapterOperationKind::Request,
            serde_json::json!({
                "method": request.method,
                "path": request.path,
                "payload": request.payload
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn test_bacnet_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<BacnetTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Bacnet,
        serde_json::json!({
            "host": request.host,
            "port": request.port.unwrap_or(47808),
            "device_id": request.device_id,
            "network_number": request.network_number.unwrap_or(0),
            "connect_timeout_seconds": 5
        }),
        Value::Null,
    )
    .await
}

pub async fn bacnet_read_property(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<BacnetReadPropertyRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Bacnet)?;
    let response = driver
        .execute(
            &serde_json::json!({
                "host": request.host,
                "port": request.port.unwrap_or(47808),
                "device_id": request.device_id,
                "network_number": request.network_number.unwrap_or(0),
                "connect_timeout_seconds": 5
            }),
            &Value::Null,
            AdapterOperationKind::ReadProperty,
            serde_json::json!({
                "object_type": request.object_type,
                "object_instance": request.object_instance,
                "property": request.property,
                "value": Value::Null
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn bacnet_write_property(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<BacnetWritePropertyRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Bacnet)?;
    let response = driver
        .execute(
            &serde_json::json!({
                "host": request.host,
                "port": request.port.unwrap_or(47808),
                "device_id": request.device_id,
                "network_number": request.network_number.unwrap_or(0),
                "connect_timeout_seconds": 5
            }),
            &Value::Null,
            AdapterOperationKind::WriteProperty,
            serde_json::json!({
                "object_type": request.object_type,
                "object_instance": request.object_instance,
                "property": request.property,
                "value": request.value
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn test_can_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CanTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Can,
        serde_json::json!({
            "gateway_address": request.gateway_address,
            "bus": request.bus.unwrap_or_else(|| "can0".to_string()),
            "connect_timeout_seconds": 5
        }),
        Value::Null,
    )
    .await
}

pub async fn can_read_frame(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CanReadFrameRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Can)?;
    let response = driver
        .execute(
            &serde_json::json!({
                "gateway_address": request.gateway_address,
                "bus": request.bus.unwrap_or_else(|| "can0".to_string()),
                "connect_timeout_seconds": 5
            }),
            &Value::Null,
            AdapterOperationKind::ReadFrame,
            serde_json::json!({
                "frame_id": request.frame_id,
                "data": []
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn can_write_frame(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CanWriteFrameRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Can)?;
    let response = driver
        .execute(
            &serde_json::json!({
                "gateway_address": request.gateway_address,
                "bus": request.bus.unwrap_or_else(|| "can0".to_string()),
                "connect_timeout_seconds": 5
            }),
            &Value::Null,
            AdapterOperationKind::WriteFrame,
            serde_json::json!({
                "frame_id": request.frame_id,
                "data": request.data
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn test_kafka_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<KafkaTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Kafka,
        kafka_public_config(
            request.brokers,
            request.client_id,
            request.connect_timeout_seconds,
        ),
        Value::Null,
    )
    .await
}

pub async fn kafka_publish(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<KafkaPublishRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Kafka)?;
    let response = driver
        .execute(
            &kafka_public_config(
                request.brokers,
                request.client_id,
                request.connect_timeout_seconds,
            ),
            &Value::Null,
            AdapterOperationKind::Publish,
            serde_json::json!({
                "topic": request.topic,
                "payload": request.payload
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn kafka_fetch_metadata(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<KafkaFetchMetadataRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Kafka)?;
    let response = driver
        .execute(
            &kafka_public_config(
                request.brokers,
                request.client_id,
                request.connect_timeout_seconds,
            ),
            &Value::Null,
            AdapterOperationKind::FetchMetadata,
            serde_json::json!({}),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn kafka_consume_test(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<KafkaConsumeTestRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Kafka)?;
    let response = driver
        .execute(
            &kafka_public_config(
                request.brokers,
                request.client_id,
                request.connect_timeout_seconds,
            ),
            &Value::Null,
            AdapterOperationKind::ConsumeTest,
            serde_json::json!({
                "topic": request.topic
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn test_amqp_adapter(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<AmqpTestRequest>,
) -> ApiResult<Json<AdapterTestResponse>> {
    require_adapter_execute(&context)?;
    legacy_test(
        AdapterKind::Amqp,
        amqp_public_config(
            request.host,
            request.port,
            request.virtual_host,
            request.exchange,
            request.connect_timeout_seconds,
        ),
        Value::Null,
    )
    .await
}

pub async fn amqp_publish(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<AmqpPublishRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Amqp)?;
    let response = driver
        .execute(
            &amqp_public_config(
                request.host,
                request.port,
                request.virtual_host,
                request.exchange,
                request.connect_timeout_seconds,
            ),
            &Value::Null,
            AdapterOperationKind::Publish,
            serde_json::json!({
                "routing_key": request.routing_key,
                "payload": request.payload
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn amqp_declare_test(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<AmqpQueueRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Amqp)?;
    let response = driver
        .execute(
            &amqp_public_config(
                request.host,
                request.port,
                request.virtual_host,
                request.exchange,
                request.connect_timeout_seconds,
            ),
            &Value::Null,
            AdapterOperationKind::DeclareTest,
            serde_json::json!({
                "queue": request.queue
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

pub async fn amqp_consume_test(
    Extension(context): Extension<RequestContext>,
    Json(request): Json<AmqpQueueRequest>,
) -> ApiResult<Json<GenericAdapterOperationResponse>> {
    require_adapter_execute(&context)?;
    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(AdapterKind::Amqp)?;
    let response = driver
        .execute(
            &amqp_public_config(
                request.host,
                request.port,
                request.virtual_host,
                request.exchange,
                request.connect_timeout_seconds,
            ),
            &Value::Null,
            AdapterOperationKind::ConsumeTest,
            serde_json::json!({
                "queue": request.queue
            }),
        )
        .await?;
    Ok(Json(GenericAdapterOperationResponse { result: response }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_delete_response() {
        let response = DeleteResponse { success: true };
        assert!(response.success);
    }

    #[test]
    fn test_catalog_has_new_drivers() {
        let registry = AdapterDriverRegistry::new();
        assert!(registry.driver(AdapterKind::Kafka).is_ok());
        assert!(registry.driver(AdapterKind::Amqp).is_ok());
    }
}
