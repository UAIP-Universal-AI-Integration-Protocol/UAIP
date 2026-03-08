//! Unified adapter management primitives.

use async_trait::async_trait;
use reqwest::Method;
use rumqttc::QoS;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};
use uaip_core::error::{Result, UaipError};

use crate::{
    amqp::{AmqpAdapter, AmqpConfig},
    bacnet::{BacnetAdapter, BacnetConfig},
    can::{CanAdapter, CanConfig},
    coap::{CoapAdapter, CoapConfig},
    grpc::{GrpcAdapter, GrpcConfig},
    http::{HttpAdapter, HttpAuth, HttpConfig},
    kafka::{KafkaAdapter, KafkaConfig},
    modbus::{ModbusAdapter, ModbusConfig},
    mqtt::{qos_from_level, MqttAdapter, MqttConfig},
    opcua::{NodeId, OpcUaAdapter, OpcUaConfig, OpcValue, SecurityMode, SecurityPolicy},
    webrtc::{DataChannelConfig, IceServer, WebRtcAdapter, WebRtcConfig},
    websocket::{WebSocketAdapter, WebSocketConfig},
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum AdapterKind {
    Http,
    Websocket,
    Mqtt,
    Modbus,
    Opcua,
    Webrtc,
    Kafka,
    Amqp,
    Grpc,
    Coap,
    Bacnet,
    Can,
}

impl AdapterKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Websocket => "websocket",
            Self::Mqtt => "mqtt",
            Self::Modbus => "modbus",
            Self::Opcua => "opcua",
            Self::Webrtc => "webrtc",
            Self::Kafka => "kafka",
            Self::Amqp => "amqp",
            Self::Grpc => "grpc",
            Self::Coap => "coap",
            Self::Bacnet => "bacnet",
            Self::Can => "can",
        }
    }
}

impl std::fmt::Display for AdapterKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdapterCapability {
    TestConnection,
    Read,
    Write,
    Publish,
    Subscribe,
    RequestResponse,
    Streaming,
    Signaling,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdapterStatus {
    Draft,
    Active,
    Inactive,
    Error,
}

impl AdapterStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Inactive => "inactive",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdapterOperationKind {
    Request,
    ReadRegisters,
    WriteRegister,
    ReadCoils,
    WriteCoil,
    ReadNode,
    WriteNode,
    BrowseNode,
    Publish,
    SubscribeTest,
    ConnectTest,
    SendMessage,
    CreateOffer,
    FetchMetadata,
    ConsumeTest,
    DeclareTest,
    UnaryCall,
    ReadProperty,
    WriteProperty,
    ReadFrame,
    WriteFrame,
}

impl AdapterOperationKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Request => "request",
            Self::ReadRegisters => "read_registers",
            Self::WriteRegister => "write_register",
            Self::ReadCoils => "read_coils",
            Self::WriteCoil => "write_coil",
            Self::ReadNode => "read_node",
            Self::WriteNode => "write_node",
            Self::BrowseNode => "browse_node",
            Self::Publish => "publish",
            Self::SubscribeTest => "subscribe_test",
            Self::ConnectTest => "connect_test",
            Self::SendMessage => "send_message",
            Self::CreateOffer => "create_offer",
            Self::FetchMetadata => "fetch_metadata",
            Self::ConsumeTest => "consume_test",
            Self::DeclareTest => "declare_test",
            Self::UnaryCall => "unary_call",
            Self::ReadProperty => "read_property",
            Self::WriteProperty => "write_property",
            Self::ReadFrame => "read_frame",
            Self::WriteFrame => "write_frame",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterTestResult {
    pub success: bool,
    pub message: String,
    #[serde(default)]
    pub details: Value,
    pub checked_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterHealthSnapshot {
    pub status: String,
    #[serde(default)]
    pub details: Value,
    pub checked_at: chrono::DateTime<chrono::Utc>,
}

#[async_trait]
pub trait AdapterDriver: Send + Sync {
    fn kind(&self) -> AdapterKind;
    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()>;
    fn capabilities(&self) -> Vec<AdapterCapability>;
    async fn test_connection(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterTestResult>;
    async fn execute(
        &self,
        config_public: &Value,
        config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value>;
    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot>;
}

fn checked_now() -> chrono::DateTime<chrono::Utc> {
    chrono::Utc::now()
}

fn parse_required<T>(value: &Value, label: &str) -> Result<T>
where
    T: for<'de> Deserialize<'de>,
{
    serde_json::from_value(value.clone())
        .map_err(|e| UaipError::InvalidConfiguration(format!("Invalid {}: {}", label, e)))
}

fn secret_is_empty(value: &Value) -> bool {
    value.is_null() || value.as_object().map(|obj| obj.is_empty()).unwrap_or(false)
}

fn parse_secret_optional<T>(value: &Value, label: &str) -> Result<Option<T>>
where
    T: for<'de> Deserialize<'de>,
{
    if secret_is_empty(value) {
        return Ok(None);
    }
    parse_required(value, label).map(Some)
}

fn tcp_probe(endpoint: &str, seconds: u64) -> impl std::future::Future<Output = Result<()>> + '_ {
    async move {
        timeout(Duration::from_secs(seconds), TcpStream::connect(endpoint))
            .await
            .map_err(|_| UaipError::Timeout(format!("Timed out connecting to {}", endpoint)))?
            .map_err(|e| {
                UaipError::ConnectionError(format!("Failed to connect to {}: {}", endpoint, e))
            })?;
        Ok(())
    }
}

fn default_true() -> bool {
    true
}

fn default_http_timeout() -> u64 {
    30
}

fn default_http_retries() -> u32 {
    3
}

fn default_http_retry_delay() -> u64 {
    1000
}

fn default_http_pool() -> usize {
    10
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct HttpPublicConfig {
    base_url: String,
    #[serde(default = "default_http_timeout")]
    timeout_seconds: u64,
    #[serde(default = "default_http_retries")]
    max_retries: u32,
    #[serde(default = "default_http_retry_delay")]
    retry_delay_ms: u64,
    #[serde(default)]
    default_headers: HashMap<String, String>,
    #[serde(default = "default_true")]
    verify_tls: bool,
    #[serde(default = "default_http_pool")]
    pool_max_idle_per_host: usize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct HttpSecretConfig {
    #[serde(default)]
    auth: Option<HttpAuth>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct HttpOperationPayload {
    method: String,
    #[serde(default)]
    path: String,
    #[serde(default)]
    body: Option<Value>,
    #[serde(default)]
    headers: HashMap<String, String>,
}

fn build_http_config(public: HttpPublicConfig, secret: Option<HttpSecretConfig>) -> HttpConfig {
    HttpConfig {
        base_url: public.base_url,
        timeout_seconds: public.timeout_seconds,
        max_retries: public.max_retries,
        retry_delay_ms: public.retry_delay_ms,
        default_headers: public.default_headers,
        auth: secret.and_then(|secret| secret.auth),
        verify_tls: public.verify_tls,
        pool_max_idle_per_host: public.pool_max_idle_per_host,
    }
}

pub struct HttpDriver;

#[async_trait]
impl AdapterDriver for HttpDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Http
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        let public: HttpPublicConfig = parse_required(config_public, "http config_public")?;
        let secret: Option<HttpSecretConfig> =
            parse_secret_optional(config_secret, "http config_secret")?;
        if public.base_url.trim().is_empty() {
            return Err(UaipError::InvalidConfiguration(
                "HTTP base_url cannot be empty".to_string(),
            ));
        }
        let _ = build_http_config(public, secret);
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::RequestResponse,
            AdapterCapability::Read,
            AdapterCapability::Write,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let public: HttpPublicConfig = parse_required(config_public, "http config_public")?;
        let secret: Option<HttpSecretConfig> =
            parse_secret_optional(config_secret, "http config_secret")?;
        let adapter = HttpAdapter::new(build_http_config(public, secret))?;
        adapter.health_check().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "HTTP endpoint reachable".to_string(),
            details: Value::Null,
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        if operation_kind != AdapterOperationKind::Request {
            return Err(UaipError::CapabilityNotSupported(format!(
                "HTTP does not support operation {}",
                operation_kind.as_str()
            )));
        }
        let public: HttpPublicConfig = parse_required(config_public, "http config_public")?;
        let secret: Option<HttpSecretConfig> =
            parse_secret_optional(config_secret, "http config_secret")?;
        let request: HttpOperationPayload = parse_required(&payload, "http payload")?;
        let adapter = HttpAdapter::new(build_http_config(public, secret))?;
        let method = Method::from_bytes(request.method.as_bytes()).map_err(|e| {
            UaipError::InvalidParameter(format!("Invalid HTTP method '{}': {}", request.method, e))
        })?;
        adapter
            .request_json(method, &request.path, request.body, request.headers)
            .await
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let test = self.test_connection(config_public, config_secret).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModbusOperationPayload {
    address: u16,
    #[serde(default)]
    count: Option<u16>,
    #[serde(default)]
    value: Option<u16>,
}

pub struct ModbusDriver;

#[async_trait]
impl AdapterDriver for ModbusDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Modbus
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        if !secret_is_empty(config_secret) {
            return Err(UaipError::InvalidConfiguration(
                "Modbus does not support config_secret".to_string(),
            ));
        }
        let config: ModbusConfig = parse_required(config_public, "modbus config_public")?;
        if config.server_address.trim().is_empty() {
            return Err(UaipError::InvalidConfiguration(
                "Modbus server_address cannot be empty".to_string(),
            ));
        }
        let _ = ModbusAdapter::new(config)?;
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::Read,
            AdapterCapability::Write,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        _config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let config: ModbusConfig = parse_required(config_public, "modbus config_public")?;
        let adapter = ModbusAdapter::new(config)?;
        adapter.health_check().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "Modbus endpoint reachable".to_string(),
            details: Value::Null,
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        _config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        let config: ModbusConfig = parse_required(config_public, "modbus config_public")?;
        let payload: ModbusOperationPayload = parse_required(&payload, "modbus payload")?;
        let adapter = ModbusAdapter::new(config)?;

        match operation_kind {
            AdapterOperationKind::ReadRegisters => {
                let values = adapter
                    .read_holding_registers(payload.address, payload.count.unwrap_or(1))
                    .await?;
                Ok(serde_json::json!({ "values": values }))
            }
            AdapterOperationKind::WriteRegister => {
                let value = payload.value.ok_or_else(|| {
                    UaipError::InvalidParameter("Modbus write_register requires value".to_string())
                })?;
                adapter
                    .write_single_register(payload.address, value)
                    .await?;
                Ok(serde_json::json!({ "status": "ok" }))
            }
            AdapterOperationKind::ReadCoils => {
                let values = adapter
                    .read_coils(payload.address, payload.count.unwrap_or(1))
                    .await?;
                Ok(serde_json::json!({ "values": values }))
            }
            AdapterOperationKind::WriteCoil => {
                let value = payload.value.ok_or_else(|| {
                    UaipError::InvalidParameter("Modbus write_coil requires value".to_string())
                })?;
                adapter
                    .write_single_coil(payload.address, value != 0)
                    .await?;
                Ok(serde_json::json!({ "status": "ok" }))
            }
            _ => Err(UaipError::CapabilityNotSupported(format!(
                "Modbus does not support operation {}",
                operation_kind.as_str()
            ))),
        }
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let _ = config_secret;
        let test = self.test_connection(config_public, &Value::Null).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

fn default_opcua_application_name() -> String {
    "UAIP Hub".to_string()
}

fn default_opcua_application_uri() -> String {
    "urn:uaip:hub".to_string()
}

fn default_opcua_connect_timeout() -> u64 {
    10
}

fn default_opcua_session_timeout() -> u64 {
    60
}

fn default_opcua_request_timeout() -> u64 {
    5
}

fn default_opcua_retries() -> u32 {
    3
}

fn default_opcua_retry_delay() -> u64 {
    1000
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OpcUaPublicConfig {
    endpoint_url: String,
    #[serde(default = "default_opcua_application_name")]
    application_name: String,
    #[serde(default = "default_opcua_application_uri")]
    application_uri: String,
    #[serde(default)]
    security_mode: Option<SecurityMode>,
    #[serde(default)]
    security_policy: Option<SecurityPolicy>,
    #[serde(default = "default_opcua_connect_timeout")]
    connection_timeout: u64,
    #[serde(default = "default_opcua_session_timeout")]
    session_timeout: u64,
    #[serde(default = "default_opcua_request_timeout")]
    request_timeout: u64,
    #[serde(default = "default_opcua_retries")]
    max_retries: u32,
    #[serde(default = "default_opcua_retry_delay")]
    retry_delay_ms: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OpcUaSecretConfig {
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    password: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OpcUaReadPayload {
    node_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OpcUaWritePayload {
    node_id: String,
    value: OpcValue,
}

fn build_opcua_config(public: OpcUaPublicConfig, secret: Option<OpcUaSecretConfig>) -> OpcUaConfig {
    OpcUaConfig {
        endpoint_url: public.endpoint_url,
        application_name: public.application_name,
        application_uri: public.application_uri,
        security_mode: public.security_mode.unwrap_or(SecurityMode::None),
        security_policy: public.security_policy.unwrap_or(SecurityPolicy::None),
        username: secret.as_ref().and_then(|secret| secret.username.clone()),
        password: secret.and_then(|secret| secret.password),
        connection_timeout: public.connection_timeout,
        session_timeout: public.session_timeout,
        request_timeout: public.request_timeout,
        max_retries: public.max_retries,
        retry_delay_ms: public.retry_delay_ms,
    }
}

pub struct OpcUaDriver;

#[async_trait]
impl AdapterDriver for OpcUaDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Opcua
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        let public: OpcUaPublicConfig = parse_required(config_public, "opcua config_public")?;
        let secret: Option<OpcUaSecretConfig> =
            parse_secret_optional(config_secret, "opcua config_secret")?;
        let _ = build_opcua_config(public, secret);
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::Read,
            AdapterCapability::Write,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let public: OpcUaPublicConfig = parse_required(config_public, "opcua config_public")?;
        let secret: Option<OpcUaSecretConfig> =
            parse_secret_optional(config_secret, "opcua config_secret")?;
        let mut adapter = OpcUaAdapter::new(build_opcua_config(public, secret))?;
        adapter.health_check().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "OPC UA endpoint reachable".to_string(),
            details: serde_json::json!({ "session_id": adapter.get_session_id() }),
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        let public: OpcUaPublicConfig = parse_required(config_public, "opcua config_public")?;
        let secret: Option<OpcUaSecretConfig> =
            parse_secret_optional(config_secret, "opcua config_secret")?;
        let mut adapter = OpcUaAdapter::new(build_opcua_config(public, secret))?;
        match operation_kind {
            AdapterOperationKind::ReadNode => {
                let request: OpcUaReadPayload = parse_required(&payload, "opcua read payload")?;
                let node = NodeId::from_string(&request.node_id)?;
                Ok(serde_json::to_value(adapter.read_node(&node).await?)?)
            }
            AdapterOperationKind::WriteNode => {
                let request: OpcUaWritePayload = parse_required(&payload, "opcua write payload")?;
                let node = NodeId::from_string(&request.node_id)?;
                adapter.write_node(&node, request.value).await?;
                Ok(serde_json::json!({ "status": "ok" }))
            }
            AdapterOperationKind::BrowseNode => {
                let request: OpcUaReadPayload = parse_required(&payload, "opcua browse payload")?;
                let node = NodeId::from_string(&request.node_id)?;
                let nodes = adapter
                    .browse_node(&node)
                    .await?
                    .into_iter()
                    .map(|node| node.to_string())
                    .collect::<Vec<_>>();
                Ok(serde_json::json!({ "nodes": nodes }))
            }
            _ => Err(UaipError::CapabilityNotSupported(format!(
                "OPC UA does not support operation {}",
                operation_kind.as_str()
            ))),
        }
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let test = self.test_connection(config_public, config_secret).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

fn default_webrtc_timeout() -> u64 {
    30
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WebRtcPublicConfig {
    #[serde(default = "IceServer::google_stun")]
    ice_servers: Vec<IceServer>,
    #[serde(default)]
    enable_audio: bool,
    #[serde(default)]
    enable_video: bool,
    #[serde(default = "default_true")]
    enable_data_channels: bool,
    #[serde(default)]
    data_channels: Vec<DataChannelConfig>,
    #[serde(default = "default_webrtc_timeout")]
    connection_timeout: u64,
}

fn build_webrtc_config(public: WebRtcPublicConfig) -> WebRtcConfig {
    WebRtcConfig {
        ice_servers: public.ice_servers,
        enable_audio: public.enable_audio,
        enable_video: public.enable_video,
        enable_data_channels: public.enable_data_channels,
        data_channels: public.data_channels,
        connection_timeout: public.connection_timeout,
    }
}

pub struct WebRtcDriver;

#[async_trait]
impl AdapterDriver for WebRtcDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Webrtc
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        if !secret_is_empty(config_secret) {
            return Err(UaipError::InvalidConfiguration(
                "WebRTC does not support config_secret".to_string(),
            ));
        }
        let public: WebRtcPublicConfig = parse_required(config_public, "webrtc config_public")?;
        let _ = build_webrtc_config(public);
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::Streaming,
            AdapterCapability::Signaling,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        _config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let public: WebRtcPublicConfig = parse_required(config_public, "webrtc config_public")?;
        let adapter = WebRtcAdapter::new(build_webrtc_config(public))?;
        let offer = adapter.create_offer().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "WebRTC signaling stack initialized".to_string(),
            details: serde_json::json!({ "sdp_type": offer.sdp_type }),
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        _config_secret: &Value,
        operation_kind: AdapterOperationKind,
        _payload: Value,
    ) -> Result<Value> {
        if operation_kind != AdapterOperationKind::CreateOffer {
            return Err(UaipError::CapabilityNotSupported(format!(
                "WebRTC does not support operation {}",
                operation_kind.as_str()
            )));
        }
        let public: WebRtcPublicConfig = parse_required(config_public, "webrtc config_public")?;
        let adapter = WebRtcAdapter::new(build_webrtc_config(public))?;
        let offer = adapter.create_offer().await?;
        Ok(serde_json::json!({
            "type": offer.sdp_type,
            "sdp": offer.sdp
        }))
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let _ = config_secret;
        let test = self.test_connection(config_public, &Value::Null).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MqttSecretConfig {
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    password: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MqttOperationPayload {
    topic: String,
    #[serde(default)]
    payload: Option<Value>,
    #[serde(default)]
    qos: usize,
    #[serde(default)]
    retain: bool,
}

fn build_mqtt_config(public: MqttConfig, secret: Option<MqttSecretConfig>) -> MqttConfig {
    MqttConfig {
        username: secret.as_ref().and_then(|secret| secret.username.clone()),
        password: secret.and_then(|secret| secret.password),
        ..public
    }
}

pub struct MqttDriver;

#[async_trait]
impl AdapterDriver for MqttDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Mqtt
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        let public: MqttConfig = parse_required(config_public, "mqtt config_public")?;
        let secret: Option<MqttSecretConfig> =
            parse_secret_optional(config_secret, "mqtt config_secret")?;
        let _ = build_mqtt_config(public, secret);
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::Publish,
            AdapterCapability::Subscribe,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        _config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let public: MqttConfig = parse_required(config_public, "mqtt config_public")?;
        tcp_probe(
            &format!("{}:{}", public.host, public.port),
            public.connection_timeout,
        )
        .await?;
        Ok(AdapterTestResult {
            success: true,
            message: "MQTT broker reachable".to_string(),
            details: Value::Null,
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        let public: MqttConfig = parse_required(config_public, "mqtt config_public")?;
        let secret: Option<MqttSecretConfig> =
            parse_secret_optional(config_secret, "mqtt config_secret")?;
        let request: MqttOperationPayload = parse_required(&payload, "mqtt payload")?;
        let (adapter, _eventloop) = MqttAdapter::new(build_mqtt_config(public, secret))?;
        match operation_kind {
            AdapterOperationKind::Publish => {
                let bytes = serde_json::to_vec(&request.payload.unwrap_or(Value::Null))?;
                adapter
                    .publish(
                        &request.topic,
                        bytes,
                        qos_from_level(request.qos),
                        request.retain,
                    )
                    .await?;
                Ok(serde_json::json!({ "status": "queued", "topic": request.topic }))
            }
            AdapterOperationKind::SubscribeTest => {
                adapter.subscribe(&request.topic, QoS::AtMostOnce).await?;
                Ok(serde_json::json!({ "status": "subscribed", "topic": request.topic }))
            }
            _ => Err(UaipError::CapabilityNotSupported(format!(
                "MQTT does not support operation {}",
                operation_kind.as_str()
            ))),
        }
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let _ = config_secret;
        let test = self.test_connection(config_public, &Value::Null).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WebSocketOperationPayload {
    #[serde(default)]
    text: Option<String>,
}

pub struct WebSocketDriver;

#[async_trait]
impl AdapterDriver for WebSocketDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Websocket
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        if !secret_is_empty(config_secret) {
            return Err(UaipError::InvalidConfiguration(
                "WebSocket does not support config_secret".to_string(),
            ));
        }
        let _: WebSocketConfig = parse_required(config_public, "websocket config_public")?;
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::Subscribe,
            AdapterCapability::Publish,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        _config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let config: WebSocketConfig = parse_required(config_public, "websocket config_public")?;
        let mut adapter = WebSocketAdapter::new(config);
        adapter.connect().await?;
        adapter.disconnect().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "WebSocket endpoint reachable".to_string(),
            details: Value::Null,
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        _config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        let config: WebSocketConfig = parse_required(config_public, "websocket config_public")?;
        let mut adapter = WebSocketAdapter::new(config);
        adapter.connect().await?;
        let response = match operation_kind {
            AdapterOperationKind::ConnectTest => serde_json::json!({ "status": "connected" }),
            AdapterOperationKind::SendMessage => {
                let request: WebSocketOperationPayload =
                    parse_required(&payload, "websocket payload")?;
                let text = request.text.ok_or_else(|| {
                    UaipError::InvalidParameter("WebSocket send_message requires text".to_string())
                })?;
                adapter.send_text(text.clone()).await?;
                serde_json::json!({ "status": "sent", "text": text })
            }
            _ => {
                return Err(UaipError::CapabilityNotSupported(format!(
                    "WebSocket does not support operation {}",
                    operation_kind.as_str()
                )))
            }
        };
        adapter.disconnect().await?;
        Ok(response)
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let _ = config_secret;
        let test = self.test_connection(config_public, &Value::Null).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct KafkaSecretConfig {
    #[serde(default, rename = "username")]
    _username: Option<String>,
    #[serde(default, rename = "password")]
    _password: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct KafkaOperationPayload {
    #[serde(default)]
    topic: Option<String>,
    #[serde(default)]
    payload: Option<Value>,
}

pub struct KafkaDriver;

#[async_trait]
impl AdapterDriver for KafkaDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Kafka
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        let _: KafkaConfig = parse_required(config_public, "kafka config_public")?;
        let _: Option<KafkaSecretConfig> =
            parse_secret_optional(config_secret, "kafka config_secret")?;
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::Publish,
            AdapterCapability::Subscribe,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        _config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let config: KafkaConfig = parse_required(config_public, "kafka config_public")?;
        let adapter = KafkaAdapter::new(config)?;
        adapter.health_check().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "Kafka broker reachable".to_string(),
            details: Value::Null,
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        _config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        let config: KafkaConfig = parse_required(config_public, "kafka config_public")?;
        let adapter = KafkaAdapter::new(config)?;
        let request: KafkaOperationPayload = parse_required(&payload, "kafka payload")?;
        match operation_kind {
            AdapterOperationKind::Publish => {
                let topic = request.topic.ok_or_else(|| {
                    UaipError::InvalidParameter("Kafka publish requires topic".to_string())
                })?;
                adapter
                    .publish(&topic, request.payload.unwrap_or(Value::Null))
                    .await
            }
            AdapterOperationKind::FetchMetadata => adapter.fetch_metadata().await,
            AdapterOperationKind::ConsumeTest => {
                let topic = request.topic.ok_or_else(|| {
                    UaipError::InvalidParameter("Kafka consume_test requires topic".to_string())
                })?;
                adapter.consume_test(&topic).await
            }
            _ => Err(UaipError::CapabilityNotSupported(format!(
                "Kafka does not support operation {}",
                operation_kind.as_str()
            ))),
        }
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let _ = config_secret;
        let test = self.test_connection(config_public, &Value::Null).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AmqpSecretConfig {
    #[serde(default, rename = "username")]
    _username: Option<String>,
    #[serde(default, rename = "password")]
    _password: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AmqpOperationPayload {
    #[serde(default)]
    queue: Option<String>,
    #[serde(default)]
    routing_key: Option<String>,
    #[serde(default)]
    payload: Option<Value>,
}

pub struct AmqpDriver;

#[async_trait]
impl AdapterDriver for AmqpDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Amqp
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        let _: AmqpConfig = parse_required(config_public, "amqp config_public")?;
        let _: Option<AmqpSecretConfig> =
            parse_secret_optional(config_secret, "amqp config_secret")?;
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::Publish,
            AdapterCapability::Subscribe,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        _config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let config: AmqpConfig = parse_required(config_public, "amqp config_public")?;
        let adapter = AmqpAdapter::new(config)?;
        adapter.health_check().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "AMQP endpoint reachable".to_string(),
            details: Value::Null,
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        _config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        let config: AmqpConfig = parse_required(config_public, "amqp config_public")?;
        let adapter = AmqpAdapter::new(config)?;
        let request: AmqpOperationPayload = parse_required(&payload, "amqp payload")?;
        match operation_kind {
            AdapterOperationKind::Publish => {
                let routing_key = request.routing_key.ok_or_else(|| {
                    UaipError::InvalidParameter("AMQP publish requires routing_key".to_string())
                })?;
                adapter
                    .publish(&routing_key, request.payload.unwrap_or(Value::Null))
                    .await
            }
            AdapterOperationKind::DeclareTest => {
                let queue = request.queue.ok_or_else(|| {
                    UaipError::InvalidParameter("AMQP declare_test requires queue".to_string())
                })?;
                adapter.declare_test(&queue).await
            }
            AdapterOperationKind::ConsumeTest => {
                let queue = request.queue.ok_or_else(|| {
                    UaipError::InvalidParameter("AMQP consume_test requires queue".to_string())
                })?;
                adapter.consume_test(&queue).await
            }
            _ => Err(UaipError::CapabilityNotSupported(format!(
                "AMQP does not support operation {}",
                operation_kind.as_str()
            ))),
        }
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let _ = config_secret;
        let test = self.test_connection(config_public, &Value::Null).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GrpcOperationPayload {
    service: String,
    method: String,
    #[serde(default)]
    payload: Value,
}

pub struct GrpcDriver;

#[async_trait]
impl AdapterDriver for GrpcDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Grpc
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        let _: GrpcConfig = parse_required(config_public, "grpc config_public")?;
        if !secret_is_empty(config_secret) {
            return Err(UaipError::InvalidConfiguration(
                "gRPC does not support config_secret".to_string(),
            ));
        }
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::RequestResponse,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        _config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let config: GrpcConfig = parse_required(config_public, "grpc config_public")?;
        let adapter = GrpcAdapter::new(config)?;
        adapter.health_check().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "gRPC endpoint reachable".to_string(),
            details: Value::Null,
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        _config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        let config: GrpcConfig = parse_required(config_public, "grpc config_public")?;
        let adapter = GrpcAdapter::new(config)?;
        match operation_kind {
            AdapterOperationKind::UnaryCall => {
                let request: GrpcOperationPayload = parse_required(&payload, "grpc payload")?;
                adapter
                    .unary_call(&request.service, &request.method, request.payload)
                    .await
            }
            _ => Err(UaipError::CapabilityNotSupported(format!(
                "gRPC does not support operation {}",
                operation_kind.as_str()
            ))),
        }
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let _ = config_secret;
        let test = self.test_connection(config_public, &Value::Null).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CoapOperationPayload {
    method: String,
    path: String,
    #[serde(default)]
    payload: Value,
}

pub struct CoapDriver;

#[async_trait]
impl AdapterDriver for CoapDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Coap
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        let _: CoapConfig = parse_required(config_public, "coap config_public")?;
        if !secret_is_empty(config_secret) {
            return Err(UaipError::InvalidConfiguration(
                "CoAP does not support config_secret".to_string(),
            ));
        }
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::RequestResponse,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        _config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let config: CoapConfig = parse_required(config_public, "coap config_public")?;
        let adapter = CoapAdapter::new(config)?;
        adapter.health_check().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "CoAP endpoint reachable".to_string(),
            details: Value::Null,
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        _config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        let config: CoapConfig = parse_required(config_public, "coap config_public")?;
        let adapter = CoapAdapter::new(config)?;
        match operation_kind {
            AdapterOperationKind::Request => {
                let request: CoapOperationPayload = parse_required(&payload, "coap payload")?;
                adapter
                    .request(&request.method, &request.path, request.payload)
                    .await
            }
            _ => Err(UaipError::CapabilityNotSupported(format!(
                "CoAP does not support operation {}",
                operation_kind.as_str()
            ))),
        }
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let _ = config_secret;
        let test = self.test_connection(config_public, &Value::Null).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BacnetOperationPayload {
    object_type: String,
    object_instance: u32,
    property: String,
    #[serde(default)]
    value: Value,
}

pub struct BacnetDriver;

#[async_trait]
impl AdapterDriver for BacnetDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Bacnet
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        let _: BacnetConfig = parse_required(config_public, "bacnet config_public")?;
        if !secret_is_empty(config_secret) {
            return Err(UaipError::InvalidConfiguration(
                "BACnet does not support config_secret".to_string(),
            ));
        }
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::Read,
            AdapterCapability::Write,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        _config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let config: BacnetConfig = parse_required(config_public, "bacnet config_public")?;
        let adapter = BacnetAdapter::new(config)?;
        adapter.health_check().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "BACnet endpoint reachable".to_string(),
            details: Value::Null,
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        _config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        let config: BacnetConfig = parse_required(config_public, "bacnet config_public")?;
        let adapter = BacnetAdapter::new(config)?;
        let request: BacnetOperationPayload = parse_required(&payload, "bacnet payload")?;
        match operation_kind {
            AdapterOperationKind::ReadProperty => {
                adapter
                    .read_property(
                        &request.object_type,
                        request.object_instance,
                        &request.property,
                    )
                    .await
            }
            AdapterOperationKind::WriteProperty => {
                adapter
                    .write_property(
                        &request.object_type,
                        request.object_instance,
                        &request.property,
                        request.value,
                    )
                    .await
            }
            _ => Err(UaipError::CapabilityNotSupported(format!(
                "BACnet does not support operation {}",
                operation_kind.as_str()
            ))),
        }
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let _ = config_secret;
        let test = self.test_connection(config_public, &Value::Null).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CanOperationPayload {
    frame_id: u32,
    #[serde(default)]
    data: Vec<u8>,
}

pub struct CanDriver;

#[async_trait]
impl AdapterDriver for CanDriver {
    fn kind(&self) -> AdapterKind {
        AdapterKind::Can
    }

    fn validate_config(&self, config_public: &Value, config_secret: &Value) -> Result<()> {
        let _: CanConfig = parse_required(config_public, "can config_public")?;
        if !secret_is_empty(config_secret) {
            return Err(UaipError::InvalidConfiguration(
                "CAN does not support config_secret".to_string(),
            ));
        }
        Ok(())
    }

    fn capabilities(&self) -> Vec<AdapterCapability> {
        vec![
            AdapterCapability::TestConnection,
            AdapterCapability::Read,
            AdapterCapability::Write,
        ]
    }

    async fn test_connection(
        &self,
        config_public: &Value,
        _config_secret: &Value,
    ) -> Result<AdapterTestResult> {
        let config: CanConfig = parse_required(config_public, "can config_public")?;
        let adapter = CanAdapter::new(config)?;
        adapter.health_check().await?;
        Ok(AdapterTestResult {
            success: true,
            message: "CAN gateway reachable".to_string(),
            details: Value::Null,
            checked_at: checked_now(),
        })
    }

    async fn execute(
        &self,
        config_public: &Value,
        _config_secret: &Value,
        operation_kind: AdapterOperationKind,
        payload: Value,
    ) -> Result<Value> {
        let config: CanConfig = parse_required(config_public, "can config_public")?;
        let adapter = CanAdapter::new(config)?;
        let request: CanOperationPayload = parse_required(&payload, "can payload")?;
        match operation_kind {
            AdapterOperationKind::ReadFrame => adapter.read_frame(request.frame_id).await,
            AdapterOperationKind::WriteFrame => {
                adapter.write_frame(request.frame_id, request.data).await
            }
            _ => Err(UaipError::CapabilityNotSupported(format!(
                "CAN does not support operation {}",
                operation_kind.as_str()
            ))),
        }
    }

    async fn health_snapshot(
        &self,
        config_public: &Value,
        config_secret: &Value,
    ) -> Result<AdapterHealthSnapshot> {
        let _ = config_secret;
        let test = self.test_connection(config_public, &Value::Null).await?;
        Ok(AdapterHealthSnapshot {
            status: "healthy".to_string(),
            details: test.details,
            checked_at: test.checked_at,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_validation_rejects_unknown_keys() {
        let driver = HttpDriver;
        let public = serde_json::json!({
            "base_url": "http://localhost:8080",
            "unexpected": true
        });
        assert!(driver.validate_config(&public, &Value::Null).is_err());
    }

    #[test]
    fn test_kinds_are_stable() {
        assert_eq!(AdapterKind::Kafka.as_str(), "kafka");
        assert_eq!(AdapterKind::Amqp.as_str(), "amqp");
        assert_eq!(AdapterKind::Grpc.as_str(), "grpc");
        assert_eq!(AdapterKind::Coap.as_str(), "coap");
        assert_eq!(AdapterKind::Bacnet.as_str(), "bacnet");
        assert_eq!(AdapterKind::Can.as_str(), "can");
    }
}
