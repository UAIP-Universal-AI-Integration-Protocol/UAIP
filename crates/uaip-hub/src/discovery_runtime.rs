//! Tenant-scoped device discovery runtime for MQTT and Modbus V1.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool, QueryBuilder};
use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::net::Ipv4Addr;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio::time::{sleep, timeout, Instant};
use tracing::{error, warn};
use uaip_adapters::{
    modbus::{ModbusAdapter, ModbusConfig},
    mqtt::{qos_from_level, MqttAdapter, MqttConfig},
};
use uaip_core::error::UaipError;
use uuid::Uuid;

use crate::api::rest::AppState;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DiscoveryProtocol {
    Mqtt,
    Modbus,
    Opcua,
    Mdns,
    Upnp,
}

impl DiscoveryProtocol {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mqtt => "mqtt",
            Self::Modbus => "modbus",
            Self::Opcua => "opcua",
            Self::Mdns => "mdns",
            Self::Upnp => "upnp",
        }
    }
}

impl FromStr for DiscoveryProtocol {
    type Err = UaipError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "mqtt" => Ok(Self::Mqtt),
            "modbus" => Ok(Self::Modbus),
            "opcua" => Ok(Self::Opcua),
            "mdns" => Ok(Self::Mdns),
            "upnp" => Ok(Self::Upnp),
            _ => Err(UaipError::InvalidParameter(format!(
                "unsupported discovery protocol '{}'",
                value
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveryProtocolDescriptor {
    pub protocol: String,
    pub available: bool,
    pub maturity: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DiscoveryProfileRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub protocol: String,
    pub enabled: bool,
    pub config: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub last_run_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DiscoveryRunRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub profile_id: Uuid,
    pub protocol: String,
    pub state: String,
    pub requested_by: String,
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub summary: serde_json::Value,
    pub error: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DiscoveryCandidateRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub profile_id: Uuid,
    pub run_id: Uuid,
    pub protocol: String,
    pub dedupe_key: String,
    pub display_name: String,
    pub endpoint: serde_json::Value,
    pub identity: serde_json::Value,
    pub capabilities: serde_json::Value,
    pub metadata: serde_json::Value,
    pub raw_payload: serde_json::Value,
    pub confidence: f64,
    pub approval_state: String,
    pub device_id: Option<String>,
    pub first_seen_at: chrono::DateTime<chrono::Utc>,
    pub last_seen_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewDiscoveryProfile {
    pub name: String,
    pub protocol: DiscoveryProtocol,
    pub enabled: bool,
    pub config: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateDiscoveryProfile {
    pub name: String,
    pub enabled: bool,
    pub config: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateFilters {
    pub run_id: Option<Uuid>,
    pub profile_id: Option<Uuid>,
    pub protocol: Option<DiscoveryProtocol>,
    pub approval_state: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApproveCandidateInput {
    pub device_id: Option<String>,
    pub name: Option<String>,
    pub device_type: Option<String>,
    pub merge_metadata: Option<serde_json::Value>,
    pub initial_configuration: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegisteredDeviceSummary {
    pub device_id: String,
    pub name: String,
    pub device_type: String,
    pub status: String,
    pub last_seen: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApprovalResult {
    pub candidate: DiscoveryCandidateRecord,
    pub device: RegisteredDeviceSummary,
    pub created: bool,
    pub duplicate: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanDispatchResult {
    pub run: DiscoveryRunRecord,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MqttPayloadFormat {
    Json,
    Raw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MqttIdentityMapping {
    pub device_id: Option<String>,
    pub name: Option<String>,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub device_type: Option<String>,
    pub capabilities: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MqttDiscoveryConfig {
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub client_id: Option<String>,
    pub topic_patterns: Vec<String>,
    pub payload_format: MqttPayloadFormat,
    #[serde(default)]
    pub identity_mapping: Option<MqttIdentityMapping>,
    pub listen_timeout_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModbusReadKind {
    Holding,
    Input,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModbusRegisterProbe {
    pub address: u16,
    pub count: u16,
    #[serde(default = "default_modbus_kind")]
    pub kind: ModbusReadKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegisterEncoding {
    Ascii,
    UInt16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterFieldMapping {
    pub address: u16,
    pub count: u16,
    #[serde(default = "default_modbus_kind")]
    pub kind: ModbusReadKind,
    #[serde(default = "default_register_encoding")]
    pub encoding: RegisterEncoding,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModbusIdentityMapping {
    pub device_id: Option<RegisterFieldMapping>,
    pub name: Option<RegisterFieldMapping>,
    pub manufacturer: Option<RegisterFieldMapping>,
    pub model: Option<RegisterFieldMapping>,
    pub device_type: Option<String>,
    #[serde(default)]
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModbusProbeStrategy {
    pub registers: Vec<ModbusRegisterProbe>,
    #[serde(default = "default_modbus_timeout_ms")]
    pub timeout_ms: u64,
    #[serde(default = "default_modbus_retries")]
    pub max_retries: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModbusDiscoveryConfig {
    pub targets: Vec<String>,
    #[serde(default = "default_modbus_port")]
    pub port: u16,
    pub unit_ids: Vec<u8>,
    pub probe_strategy: ModbusProbeStrategy,
    #[serde(default)]
    pub identity_mapping: Option<ModbusIdentityMapping>,
}

#[derive(Debug, Clone)]
pub struct DiscoveredCandidate {
    pub protocol: DiscoveryProtocol,
    pub dedupe_key: String,
    pub display_name: String,
    pub endpoint: serde_json::Value,
    pub identity: serde_json::Value,
    pub capabilities: serde_json::Value,
    pub metadata: serde_json::Value,
    pub raw_payload: serde_json::Value,
    pub confidence: f64,
}

#[derive(Debug, Clone)]
struct ObservedMqttMessage {
    topic: String,
    payload: Vec<u8>,
}

fn default_modbus_port() -> u16 {
    502
}

fn default_modbus_timeout_ms() -> u64 {
    1_500
}

fn default_modbus_retries() -> u32 {
    1
}

fn default_modbus_kind() -> ModbusReadKind {
    ModbusReadKind::Holding
}

fn default_register_encoding() -> RegisterEncoding {
    RegisterEncoding::Ascii
}

pub fn supported_protocols() -> Vec<DiscoveryProtocolDescriptor> {
    vec![
        DiscoveryProtocolDescriptor {
            protocol: "mqtt".to_string(),
            available: true,
            maturity: "v1".to_string(),
            description: "Broker subscription discovery using configured topic patterns."
                .to_string(),
        },
        DiscoveryProtocolDescriptor {
            protocol: "modbus".to_string(),
            available: true,
            maturity: "v1".to_string(),
            description:
                "Modbus TCP endpoint discovery through IP/CIDR targets and probe registers."
                    .to_string(),
        },
        DiscoveryProtocolDescriptor {
            protocol: "opcua".to_string(),
            available: false,
            maturity: "planned".to_string(),
            description: "Reserved for a future real OPC UA client implementation.".to_string(),
        },
        DiscoveryProtocolDescriptor {
            protocol: "mdns".to_string(),
            available: false,
            maturity: "planned".to_string(),
            description: "Reserved for a future LAN inventory pass using mDNS.".to_string(),
        },
        DiscoveryProtocolDescriptor {
            protocol: "upnp".to_string(),
            available: false,
            maturity: "planned".to_string(),
            description: "Reserved for a future LAN inventory pass using UPnP/SSDP.".to_string(),
        },
    ]
}

pub fn validate_profile_config(
    protocol: DiscoveryProtocol,
    config: &serde_json::Value,
) -> Result<(), UaipError> {
    match protocol {
        DiscoveryProtocol::Mqtt => {
            let parsed: MqttDiscoveryConfig =
                serde_json::from_value(config.clone()).map_err(|e| {
                    UaipError::InvalidParameter(format!("invalid mqtt discovery config: {}", e))
                })?;
            if parsed.host.trim().is_empty()
                || parsed.topic_patterns.is_empty()
                || parsed.listen_timeout_ms == 0
            {
                return Err(UaipError::InvalidParameter(
                    "mqtt discovery profile requires host, topic_patterns and listen_timeout_ms"
                        .to_string(),
                ));
            }
        }
        DiscoveryProtocol::Modbus => {
            let parsed: ModbusDiscoveryConfig =
                serde_json::from_value(config.clone()).map_err(|e| {
                    UaipError::InvalidParameter(format!("invalid modbus discovery config: {}", e))
                })?;
            if parsed.targets.is_empty()
                || parsed.unit_ids.is_empty()
                || parsed.probe_strategy.registers.is_empty()
            {
                return Err(UaipError::InvalidParameter(
                    "modbus discovery profile requires targets, unit_ids and probe_strategy.registers".to_string(),
                ));
            }
        }
        _ => {
            return Err(UaipError::InvalidParameter(format!(
                "protocol '{}' is not implemented yet",
                protocol.as_str()
            )));
        }
    }
    Ok(())
}

pub async fn list_profiles(
    db_pool: &PgPool,
    tenant_id: Uuid,
) -> Result<Vec<DiscoveryProfileRecord>, UaipError> {
    sqlx::query_as::<_, DiscoveryProfileRecord>(
        "SELECT id, tenant_id, name, protocol, enabled, config, created_at, updated_at, last_run_at
         FROM discovery_profiles
         WHERE tenant_id = $1
         ORDER BY updated_at DESC, created_at DESC",
    )
    .bind(tenant_id)
    .fetch_all(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to list discovery profiles: {}", e)))
}

pub async fn get_profile(
    db_pool: &PgPool,
    tenant_id: Uuid,
    profile_id: Uuid,
) -> Result<DiscoveryProfileRecord, UaipError> {
    sqlx::query_as::<_, DiscoveryProfileRecord>(
        "SELECT id, tenant_id, name, protocol, enabled, config, created_at, updated_at, last_run_at
         FROM discovery_profiles
         WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(profile_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to fetch discovery profile: {}", e)))?
    .ok_or_else(|| UaipError::NotFound(format!("discovery profile '{}' not found", profile_id)))
}

pub async fn create_profile(
    db_pool: &PgPool,
    tenant_id: Uuid,
    input: NewDiscoveryProfile,
) -> Result<DiscoveryProfileRecord, UaipError> {
    if input.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter(
            "profile name cannot be empty".to_string(),
        ));
    }
    validate_profile_config(input.protocol, &input.config)?;

    sqlx::query_as::<_, DiscoveryProfileRecord>(
        "INSERT INTO discovery_profiles (tenant_id, name, protocol, enabled, config)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, tenant_id, name, protocol, enabled, config, created_at, updated_at, last_run_at",
    )
    .bind(tenant_id)
    .bind(input.name.trim())
    .bind(input.protocol.as_str())
    .bind(input.enabled)
    .bind(input.config)
    .fetch_one(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to create discovery profile: {}", e)))
}

pub async fn update_profile(
    db_pool: &PgPool,
    tenant_id: Uuid,
    profile_id: Uuid,
    input: UpdateDiscoveryProfile,
) -> Result<DiscoveryProfileRecord, UaipError> {
    let existing = get_profile(db_pool, tenant_id, profile_id).await?;
    let protocol = DiscoveryProtocol::from_str(&existing.protocol)?;
    validate_profile_config(protocol, &input.config)?;

    sqlx::query_as::<_, DiscoveryProfileRecord>(
        "UPDATE discovery_profiles
         SET name = $1, enabled = $2, config = $3, updated_at = NOW()
         WHERE tenant_id = $4 AND id = $5
         RETURNING id, tenant_id, name, protocol, enabled, config, created_at, updated_at, last_run_at",
    )
    .bind(input.name.trim())
    .bind(input.enabled)
    .bind(input.config)
    .bind(tenant_id)
    .bind(profile_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to update discovery profile: {}", e)))?
    .ok_or_else(|| UaipError::NotFound(format!("discovery profile '{}' not found", profile_id)))
}

pub async fn delete_profile(
    db_pool: &PgPool,
    tenant_id: Uuid,
    profile_id: Uuid,
) -> Result<(), UaipError> {
    let result = sqlx::query("DELETE FROM discovery_profiles WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(profile_id)
        .execute(db_pool)
        .await
        .map_err(|e| {
            UaipError::DatabaseError(format!("failed to delete discovery profile: {}", e))
        })?;
    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!(
            "discovery profile '{}' not found",
            profile_id
        )));
    }
    Ok(())
}

pub async fn list_runs(
    db_pool: &PgPool,
    tenant_id: Uuid,
    profile_id: Option<Uuid>,
) -> Result<Vec<DiscoveryRunRecord>, UaipError> {
    let mut builder = QueryBuilder::new(
        "SELECT id, tenant_id, profile_id, protocol, state, requested_by, started_at, completed_at, summary, error, created_at
         FROM discovery_runs WHERE tenant_id = ",
    );
    builder.push_bind(tenant_id);
    if let Some(profile_id) = profile_id {
        builder.push(" AND profile_id = ").push_bind(profile_id);
    }
    builder.push(" ORDER BY created_at DESC");
    builder
        .build_query_as::<DiscoveryRunRecord>()
        .fetch_all(db_pool)
        .await
        .map_err(|e| UaipError::DatabaseError(format!("failed to list discovery runs: {}", e)))
}

pub async fn get_run(
    db_pool: &PgPool,
    tenant_id: Uuid,
    run_id: Uuid,
) -> Result<DiscoveryRunRecord, UaipError> {
    sqlx::query_as::<_, DiscoveryRunRecord>(
        "SELECT id, tenant_id, profile_id, protocol, state, requested_by, started_at, completed_at, summary, error, created_at
         FROM discovery_runs WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(run_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to fetch discovery run: {}", e)))?
    .ok_or_else(|| UaipError::NotFound(format!("discovery run '{}' not found", run_id)))
}

pub async fn list_candidates(
    db_pool: &PgPool,
    tenant_id: Uuid,
    filters: CandidateFilters,
) -> Result<Vec<DiscoveryCandidateRecord>, UaipError> {
    let mut builder = QueryBuilder::new(
        "SELECT id, tenant_id, profile_id, run_id, protocol, dedupe_key, display_name, endpoint, identity, capabilities, metadata, raw_payload,
                confidence, approval_state, device_id, first_seen_at, last_seen_at
         FROM discovery_candidates WHERE tenant_id = ",
    );
    builder.push_bind(tenant_id);
    if let Some(run_id) = filters.run_id {
        builder.push(" AND run_id = ").push_bind(run_id);
    }
    if let Some(profile_id) = filters.profile_id {
        builder.push(" AND profile_id = ").push_bind(profile_id);
    }
    if let Some(protocol) = filters.protocol {
        builder
            .push(" AND protocol = ")
            .push_bind(protocol.as_str());
    }
    if let Some(approval_state) = filters.approval_state {
        builder
            .push(" AND approval_state = ")
            .push_bind(approval_state);
    }
    builder.push(" ORDER BY last_seen_at DESC, first_seen_at DESC");
    builder
        .build_query_as::<DiscoveryCandidateRecord>()
        .fetch_all(db_pool)
        .await
        .map_err(|e| {
            UaipError::DatabaseError(format!("failed to list discovery candidates: {}", e))
        })
}

pub async fn get_candidate(
    db_pool: &PgPool,
    tenant_id: Uuid,
    candidate_id: Uuid,
) -> Result<DiscoveryCandidateRecord, UaipError> {
    sqlx::query_as::<_, DiscoveryCandidateRecord>(
        "SELECT id, tenant_id, profile_id, run_id, protocol, dedupe_key, display_name, endpoint, identity, capabilities, metadata, raw_payload,
                confidence, approval_state, device_id, first_seen_at, last_seen_at
         FROM discovery_candidates WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(candidate_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to fetch discovery candidate: {}", e)))?
    .ok_or_else(|| UaipError::NotFound(format!("discovery candidate '{}' not found", candidate_id)))
}

pub async fn dispatch_scan(
    state: Arc<AppState>,
    tenant_id: Uuid,
    requested_by: String,
    profile_id: Uuid,
) -> Result<ScanDispatchResult, UaipError> {
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?
        .clone();
    let profile = get_profile(&db_pool, tenant_id, profile_id).await?;
    if !profile.enabled {
        return Err(UaipError::InvalidState(format!(
            "discovery profile '{}' is disabled",
            profile_id
        )));
    }

    let run = sqlx::query_as::<_, DiscoveryRunRecord>(
        "INSERT INTO discovery_runs (tenant_id, profile_id, protocol, state, requested_by)
         VALUES ($1, $2, $3, 'queued', $4)
         RETURNING id, tenant_id, profile_id, protocol, state, requested_by, started_at, completed_at, summary, error, created_at",
    )
    .bind(tenant_id)
    .bind(profile_id)
    .bind(&profile.protocol)
    .bind(requested_by.clone())
    .fetch_one(&db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to create discovery run: {}", e)))?;

    tokio::spawn(async move {
        if let Err(run_error) =
            execute_run(state, run.id, tenant_id, profile_id, requested_by).await
        {
            error!("device discovery run {} failed: {}", run.id, run_error);
        }
    });

    Ok(ScanDispatchResult { run })
}

async fn execute_run(
    state: Arc<AppState>,
    run_id: Uuid,
    tenant_id: Uuid,
    profile_id: Uuid,
    requested_by: String,
) -> Result<(), UaipError> {
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?
        .clone();

    sqlx::query("UPDATE discovery_runs SET state = 'running', started_at = NOW(), error = NULL WHERE id = $1")
        .bind(run_id)
        .execute(&db_pool)
        .await
        .map_err(|e| UaipError::DatabaseError(format!("failed to mark discovery run running: {}", e)))?;

    let profile = get_profile(&db_pool, tenant_id, profile_id).await?;
    let protocol = DiscoveryProtocol::from_str(&profile.protocol)?;
    let scan_result = match protocol {
        DiscoveryProtocol::Mqtt => {
            let config: MqttDiscoveryConfig = serde_json::from_value(profile.config.clone())
                .map_err(|e| {
                    UaipError::InvalidParameter(format!("invalid mqtt discovery config: {}", e))
                })?;
            scan_mqtt_profile(config).await
        }
        DiscoveryProtocol::Modbus => {
            let config: ModbusDiscoveryConfig = serde_json::from_value(profile.config.clone())
                .map_err(|e| {
                    UaipError::InvalidParameter(format!("invalid modbus discovery config: {}", e))
                })?;
            scan_modbus_profile(config).await
        }
        _ => Err(UaipError::InvalidParameter(format!(
            "protocol '{}' is not implemented yet",
            protocol.as_str()
        ))),
    };

    match scan_result {
        Ok(candidates) => {
            let mut count = 0usize;
            for candidate in candidates {
                upsert_candidate(&db_pool, tenant_id, profile_id, run_id, candidate).await?;
                count += 1;
            }
            sqlx::query(
                "UPDATE discovery_runs
                 SET state = 'completed', completed_at = NOW(), summary = $1
                 WHERE id = $2 AND tenant_id = $3",
            )
            .bind(serde_json::json!({
                "requested_by": requested_by,
                "candidates_count": count,
            }))
            .bind(run_id)
            .bind(tenant_id)
            .execute(&db_pool)
            .await
            .map_err(|e| {
                UaipError::DatabaseError(format!("failed to mark discovery run complete: {}", e))
            })?;
            sqlx::query(
                "UPDATE discovery_profiles SET last_run_at = NOW(), updated_at = NOW() WHERE id = $1 AND tenant_id = $2",
            )
            .bind(profile_id)
            .bind(tenant_id)
            .execute(&db_pool)
            .await
            .map_err(|e| UaipError::DatabaseError(format!("failed to update discovery profile run time: {}", e)))?;
            Ok(())
        }
        Err(scan_error) => {
            sqlx::query(
                "UPDATE discovery_runs
                 SET state = 'failed', completed_at = NOW(), error = $1, summary = $2
                 WHERE id = $3 AND tenant_id = $4",
            )
            .bind(scan_error.to_string())
            .bind(serde_json::json!({
                "requested_by": requested_by,
                "failed": true,
            }))
            .bind(run_id)
            .bind(tenant_id)
            .execute(&db_pool)
            .await
            .map_err(|e| {
                UaipError::DatabaseError(format!("failed to mark discovery run failed: {}", e))
            })?;
            Err(scan_error)
        }
    }
}

async fn upsert_candidate(
    db_pool: &PgPool,
    tenant_id: Uuid,
    profile_id: Uuid,
    run_id: Uuid,
    candidate: DiscoveredCandidate,
) -> Result<DiscoveryCandidateRecord, UaipError> {
    sqlx::query_as::<_, DiscoveryCandidateRecord>(
        "INSERT INTO discovery_candidates (
            tenant_id, profile_id, run_id, protocol, dedupe_key, display_name, endpoint, identity,
            capabilities, metadata, raw_payload, confidence, approval_state
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'new')
         ON CONFLICT (tenant_id, protocol, dedupe_key)
         DO UPDATE SET
            profile_id = EXCLUDED.profile_id,
            run_id = EXCLUDED.run_id,
            display_name = EXCLUDED.display_name,
            endpoint = EXCLUDED.endpoint,
            identity = EXCLUDED.identity,
            capabilities = EXCLUDED.capabilities,
            metadata = EXCLUDED.metadata,
            raw_payload = EXCLUDED.raw_payload,
            confidence = EXCLUDED.confidence,
            last_seen_at = NOW()
         RETURNING id, tenant_id, profile_id, run_id, protocol, dedupe_key, display_name, endpoint, identity, capabilities, metadata, raw_payload,
                   confidence, approval_state, device_id, first_seen_at, last_seen_at",
    )
    .bind(tenant_id)
    .bind(profile_id)
    .bind(run_id)
    .bind(candidate.protocol.as_str())
    .bind(candidate.dedupe_key)
    .bind(candidate.display_name)
    .bind(candidate.endpoint)
    .bind(candidate.identity)
    .bind(candidate.capabilities)
    .bind(candidate.metadata)
    .bind(candidate.raw_payload)
    .bind(candidate.confidence)
    .fetch_one(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to persist discovery candidate: {}", e)))
}

pub async fn ignore_candidate(
    db_pool: &PgPool,
    tenant_id: Uuid,
    candidate_id: Uuid,
) -> Result<DiscoveryCandidateRecord, UaipError> {
    sqlx::query_as::<_, DiscoveryCandidateRecord>(
        "UPDATE discovery_candidates
         SET approval_state = 'ignored', last_seen_at = NOW()
         WHERE tenant_id = $1 AND id = $2
         RETURNING id, tenant_id, profile_id, run_id, protocol, dedupe_key, display_name, endpoint, identity, capabilities, metadata, raw_payload,
                   confidence, approval_state, device_id, first_seen_at, last_seen_at",
    )
    .bind(tenant_id)
    .bind(candidate_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to ignore discovery candidate: {}", e)))?
    .ok_or_else(|| UaipError::NotFound(format!("discovery candidate '{}' not found", candidate_id)))
}

pub async fn approve_candidate(
    db_pool: &PgPool,
    tenant_id: Uuid,
    candidate_id: Uuid,
    input: ApproveCandidateInput,
) -> Result<ApprovalResult, UaipError> {
    let candidate = get_candidate(db_pool, tenant_id, candidate_id).await?;
    let identity = candidate.identity.as_object().cloned().unwrap_or_default();

    let selected_name = input
        .name
        .filter(|value| !value.trim().is_empty())
        .or_else(|| identity.get("name").and_then(json_value_to_string))
        .unwrap_or_else(|| candidate.display_name.clone());
    let selected_type = input
        .device_type
        .filter(|value| !value.trim().is_empty())
        .or_else(|| identity.get("device_type").and_then(json_value_to_string))
        .unwrap_or_else(|| candidate.protocol.clone());
    let target_device_id = input
        .device_id
        .filter(|value| !value.trim().is_empty())
        .or_else(|| identity.get("device_id").and_then(json_value_to_string))
        .unwrap_or_else(|| generated_device_id(&candidate));

    if let Some(existing_device_id) =
        sqlx::query_scalar::<_, String>("SELECT device_id FROM devices WHERE device_id = $1")
            .bind(&target_device_id)
            .fetch_optional(db_pool)
            .await
            .map_err(|e| {
                UaipError::DatabaseError(format!("failed to check existing device: {}", e))
            })?
    {
        let updated = sqlx::query_as::<_, DiscoveryCandidateRecord>(
            "UPDATE discovery_candidates
             SET approval_state = 'duplicate', device_id = $1, last_seen_at = NOW()
             WHERE tenant_id = $2 AND id = $3
             RETURNING id, tenant_id, profile_id, run_id, protocol, dedupe_key, display_name, endpoint, identity, capabilities, metadata, raw_payload,
                       confidence, approval_state, device_id, first_seen_at, last_seen_at",
        )
        .bind(&existing_device_id)
        .bind(tenant_id)
        .bind(candidate_id)
        .fetch_one(db_pool)
        .await
        .map_err(|e| UaipError::DatabaseError(format!("failed to update duplicate candidate: {}", e)))?;

        return Ok(ApprovalResult {
            candidate: updated,
            device: RegisteredDeviceSummary {
                device_id: existing_device_id,
                name: selected_name,
                device_type: selected_type,
                status: "offline".to_string(),
                last_seen: None,
            },
            created: false,
            duplicate: true,
        });
    }

    let manufacturer = identity
        .get("manufacturer")
        .and_then(json_value_to_string)
        .unwrap_or_else(|| selected_name.clone());
    let model = identity
        .get("model")
        .and_then(json_value_to_string)
        .unwrap_or_else(|| selected_type.clone());
    let mut metadata = BTreeMap::new();
    metadata.insert(
        "name".to_string(),
        serde_json::Value::String(selected_name.clone()),
    );
    metadata.insert(
        "device_type".to_string(),
        serde_json::Value::String(selected_type.clone()),
    );
    metadata.insert(
        "registered_via".to_string(),
        serde_json::Value::String("discovery".to_string()),
    );
    metadata.insert(
        "discovery_protocol".to_string(),
        serde_json::Value::String(candidate.protocol.clone()),
    );
    metadata.insert(
        "discovery_profile_id".to_string(),
        serde_json::Value::String(candidate.profile_id.to_string()),
    );
    metadata.insert("discovery_endpoint".to_string(), candidate.endpoint.clone());
    metadata.insert("discovery_identity".to_string(), candidate.identity.clone());
    metadata.insert("discovery_metadata".to_string(), candidate.metadata.clone());
    if let Some(merge_metadata) = input.merge_metadata {
        if let Some(object) = merge_metadata.as_object() {
            for (key, value) in object {
                metadata.insert(key.clone(), value.clone());
            }
        }
    }

    sqlx::query(
        "INSERT INTO devices (
             id, tenant_id, device_id, mac_address, manufacturer, model, firmware_version,
             status, capabilities, metadata, configuration
         ) VALUES ($1, $2, $3, $4, $5, $6, NULL, 'offline', $7, $8, $9)",
    )
    .bind(Uuid::new_v4())
    .bind(tenant_id)
    .bind(&target_device_id)
    .bind(generated_mac_address(&candidate))
    .bind(manufacturer)
    .bind(model)
    .bind(candidate.capabilities.clone())
    .bind(serde_json::Value::Object(metadata.into_iter().collect()))
    .bind(
        input
            .initial_configuration
            .unwrap_or_else(|| serde_json::json!({})),
    )
    .execute(db_pool)
    .await
    .map_err(|e| {
        UaipError::DatabaseError(format!("failed to create device from candidate: {}", e))
    })?;

    let updated = sqlx::query_as::<_, DiscoveryCandidateRecord>(
        "UPDATE discovery_candidates
         SET approval_state = 'registered', device_id = $1, last_seen_at = NOW()
         WHERE tenant_id = $2 AND id = $3
         RETURNING id, tenant_id, profile_id, run_id, protocol, dedupe_key, display_name, endpoint, identity, capabilities, metadata, raw_payload,
                   confidence, approval_state, device_id, first_seen_at, last_seen_at",
    )
    .bind(&target_device_id)
    .bind(tenant_id)
    .bind(candidate_id)
    .fetch_one(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to mark candidate registered: {}", e)))?;

    Ok(ApprovalResult {
        candidate: updated,
        device: RegisteredDeviceSummary {
            device_id: target_device_id,
            name: selected_name,
            device_type: selected_type,
            status: "offline".to_string(),
            last_seen: None,
        },
        created: true,
        duplicate: false,
    })
}

async fn scan_mqtt_profile(
    config: MqttDiscoveryConfig,
) -> Result<Vec<DiscoveredCandidate>, UaipError> {
    let observed = Arc::new(Mutex::new(Vec::<ObservedMqttMessage>::new()));
    let store = Arc::clone(&observed);

    let (mut adapter, mut event_loop) = MqttAdapter::new(MqttConfig {
        host: config.host.clone(),
        port: config.port,
        client_id: config
            .client_id
            .clone()
            .unwrap_or_else(|| format!("uaip-discovery-{}", Uuid::new_v4().simple())),
        username: config.username.clone(),
        password: config.password.clone(),
        keep_alive: 15,
        clean_session: true,
        max_packet_size: 512 * 1024,
        connection_timeout: 10,
    })?;

    adapter.set_message_handler(move |topic, payload| {
        let store = Arc::clone(&store);
        tokio::spawn(async move {
            store
                .lock()
                .await
                .push(ObservedMqttMessage { topic, payload });
        });
        Ok(())
    });

    for topic in &config.topic_patterns {
        adapter.subscribe(topic, qos_from_level(0)).await?;
    }

    let adapter = Arc::new(adapter);
    let deadline = Instant::now() + Duration::from_millis(config.listen_timeout_ms);
    let runner = Arc::clone(&adapter);
    let loop_task = tokio::spawn(async move {
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            match timeout(remaining, runner.poll_event(&mut event_loop)).await {
                Ok(Ok(event)) => {
                    if let Err(event_error) = runner.handle_event(event).await {
                        warn!("mqtt discovery event handling error: {}", event_error);
                    }
                }
                Ok(Err(poll_error)) => {
                    warn!("mqtt discovery polling error: {}", poll_error);
                    sleep(Duration::from_millis(150)).await;
                }
                Err(_) => break,
            }
        }
    });

    let _ = loop_task.await;
    let _ = adapter.disconnect().await;

    let messages = observed.lock().await.clone();
    let mut candidates = Vec::new();
    for message in messages {
        candidates.push(mqtt_message_to_candidate(&config, message)?);
    }
    Ok(candidates)
}

async fn scan_modbus_profile(
    config: ModbusDiscoveryConfig,
) -> Result<Vec<DiscoveredCandidate>, UaipError> {
    let mut candidates = Vec::new();
    for host in expand_targets(&config.targets)? {
        let host_text = host.to_string();
        let server_address = format!("{}:{}", host_text, config.port);
        if !is_port_open(&server_address, config.probe_strategy.timeout_ms).await {
            continue;
        }

        for unit_id in &config.unit_ids {
            let adapter = ModbusAdapter::new(ModbusConfig {
                server_address: server_address.clone(),
                unit_id: *unit_id,
                connection_timeout: seconds_from_ms(config.probe_strategy.timeout_ms),
                read_timeout: seconds_from_ms(config.probe_strategy.timeout_ms),
                write_timeout: seconds_from_ms(config.probe_strategy.timeout_ms),
                max_retries: config.probe_strategy.max_retries,
                retry_delay_ms: 100,
            })?;

            let mut probe_dump = Vec::new();
            let mut detected = false;
            for probe in &config.probe_strategy.registers {
                let result = match probe.kind {
                    ModbusReadKind::Holding => {
                        adapter
                            .read_holding_registers(probe.address, probe.count)
                            .await
                    }
                    ModbusReadKind::Input => {
                        adapter
                            .read_input_registers(probe.address, probe.count)
                            .await
                    }
                };
                if let Ok(values) = result {
                    probe_dump.push(serde_json::json!({
                        "kind": kind_as_str(probe.kind),
                        "address": probe.address,
                        "count": probe.count,
                        "values": values,
                    }));
                    detected = true;
                    break;
                }
            }

            if !detected {
                continue;
            }

            let mut identity = serde_json::Map::new();
            let fallback_name = format!("modbus-{}-unit-{}", host_text, unit_id);
            let mut display_name = fallback_name.clone();
            let mut capabilities = Vec::new();

            if let Some(mapping) = &config.identity_mapping {
                if let Some(field) = &mapping.device_id {
                    if let Ok(value) = read_modbus_identity_field(&adapter, field).await {
                        identity.insert("device_id".to_string(), serde_json::Value::String(value));
                    }
                }
                if let Some(field) = &mapping.name {
                    if let Ok(value) = read_modbus_identity_field(&adapter, field).await {
                        display_name = value.clone();
                        identity.insert("name".to_string(), serde_json::Value::String(value));
                    }
                } else {
                    identity.insert(
                        "name".to_string(),
                        serde_json::Value::String(display_name.clone()),
                    );
                }
                if let Some(field) = &mapping.manufacturer {
                    if let Ok(value) = read_modbus_identity_field(&adapter, field).await {
                        identity
                            .insert("manufacturer".to_string(), serde_json::Value::String(value));
                    }
                }
                if let Some(field) = &mapping.model {
                    if let Ok(value) = read_modbus_identity_field(&adapter, field).await {
                        identity.insert("model".to_string(), serde_json::Value::String(value));
                    }
                }
                identity.insert(
                    "device_type".to_string(),
                    serde_json::Value::String(
                        mapping
                            .device_type
                            .clone()
                            .unwrap_or_else(|| "modbus".to_string()),
                    ),
                );
                capabilities = mapping.capabilities.clone();
            } else {
                identity.insert(
                    "name".to_string(),
                    serde_json::Value::String(display_name.clone()),
                );
                identity.insert(
                    "device_type".to_string(),
                    serde_json::Value::String("modbus".to_string()),
                );
            }

            let dedupe_key = identity
                .get("device_id")
                .and_then(json_value_to_string)
                .unwrap_or_else(|| format!("{}:{}:{}", host_text, config.port, unit_id));
            let confidence = if dedupe_key.contains(':') { 0.58 } else { 0.88 };

            candidates.push(DiscoveredCandidate {
                protocol: DiscoveryProtocol::Modbus,
                dedupe_key,
                display_name,
                endpoint: serde_json::json!({
                    "host": host_text,
                    "port": config.port,
                    "unit_id": unit_id,
                }),
                identity: serde_json::Value::Object(identity),
                capabilities: serde_json::Value::Array(
                    capabilities
                        .into_iter()
                        .map(serde_json::Value::String)
                        .collect(),
                ),
                metadata: serde_json::json!({
                    "source": "modbus",
                    "probe_strategy": config.probe_strategy.registers,
                }),
                raw_payload: serde_json::json!({ "probe_values": probe_dump }),
                confidence,
            });
        }
    }
    Ok(candidates)
}

fn mqtt_message_to_candidate(
    config: &MqttDiscoveryConfig,
    message: ObservedMqttMessage,
) -> Result<DiscoveredCandidate, UaipError> {
    let raw_text = String::from_utf8_lossy(&message.payload).to_string();
    let parsed_payload = match config.payload_format {
        MqttPayloadFormat::Json => serde_json::from_slice::<serde_json::Value>(&message.payload)
            .unwrap_or_else(|_| serde_json::json!({ "raw": raw_text })),
        MqttPayloadFormat::Raw => serde_json::json!({ "raw": raw_text }),
    };

    let mapping = config.identity_mapping.as_ref();
    let identity_device_id = mapping
        .and_then(|item| item.device_id.as_deref())
        .and_then(|path| extract_json_path(&parsed_payload, path))
        .and_then(json_value_to_string);
    let name = mapping
        .and_then(|item| item.name.as_deref())
        .and_then(|path| extract_json_path(&parsed_payload, path))
        .and_then(json_value_to_string)
        .unwrap_or_else(|| message.topic.clone());
    let manufacturer = mapping
        .and_then(|item| item.manufacturer.as_deref())
        .and_then(|path| extract_json_path(&parsed_payload, path))
        .and_then(json_value_to_string);
    let model = mapping
        .and_then(|item| item.model.as_deref())
        .and_then(|path| extract_json_path(&parsed_payload, path))
        .and_then(json_value_to_string);
    let device_type = mapping
        .and_then(|item| item.device_type.as_deref())
        .and_then(|path| extract_json_path(&parsed_payload, path))
        .and_then(json_value_to_string)
        .unwrap_or_else(|| "mqtt".to_string());
    let capabilities = mapping
        .and_then(|item| item.capabilities.as_deref())
        .and_then(|path| extract_json_path(&parsed_payload, path))
        .map(json_value_to_capabilities)
        .unwrap_or_default();

    let stable_identity = identity_device_id
        .clone()
        .or_else(|| manufacturer.clone())
        .or_else(|| model.clone())
        .unwrap_or_else(|| name.clone());
    let dedupe_key = identity_device_id
        .clone()
        .unwrap_or_else(|| format!("{}:{}:{}", config.host, message.topic, stable_identity));

    Ok(DiscoveredCandidate {
        protocol: DiscoveryProtocol::Mqtt,
        dedupe_key,
        display_name: name.clone(),
        endpoint: serde_json::json!({
            "host": config.host,
            "port": config.port,
            "topic": message.topic,
        }),
        identity: serde_json::json!({
            "device_id": identity_device_id,
            "name": name,
            "manufacturer": manufacturer,
            "model": model,
            "device_type": device_type,
        }),
        capabilities: serde_json::Value::Array(
            capabilities
                .into_iter()
                .map(serde_json::Value::String)
                .collect(),
        ),
        metadata: serde_json::json!({
            "source": "mqtt",
            "payload_format": match config.payload_format {
                MqttPayloadFormat::Json => "json",
                MqttPayloadFormat::Raw => "raw",
            },
        }),
        raw_payload: parsed_payload,
        confidence: if identity_device_id.is_some() {
            0.92
        } else {
            0.66
        },
    })
}

async fn read_modbus_identity_field(
    adapter: &ModbusAdapter,
    mapping: &RegisterFieldMapping,
) -> Result<String, UaipError> {
    let registers = match mapping.kind {
        ModbusReadKind::Holding => {
            adapter
                .read_holding_registers(mapping.address, mapping.count)
                .await?
        }
        ModbusReadKind::Input => {
            adapter
                .read_input_registers(mapping.address, mapping.count)
                .await?
        }
    };
    Ok(match mapping.encoding {
        RegisterEncoding::Ascii => decode_registers_ascii(&registers),
        RegisterEncoding::UInt16 => registers.first().copied().unwrap_or_default().to_string(),
    })
}

fn decode_registers_ascii(registers: &[u16]) -> String {
    let mut bytes = Vec::with_capacity(registers.len() * 2);
    for register in registers {
        bytes.extend_from_slice(&register.to_be_bytes());
    }
    String::from_utf8_lossy(&bytes)
        .trim_matches(char::from(0))
        .trim()
        .to_string()
}

fn generated_device_id(candidate: &DiscoveryCandidateRecord) -> String {
    format!(
        "discovered-{}",
        stable_discovery_suffix(&candidate.dedupe_key)
    )
}

fn generated_mac_address(candidate: &DiscoveryCandidateRecord) -> String {
    format!(
        "discovery-{}",
        stable_discovery_suffix(&candidate.dedupe_key)
    )
}

fn seconds_from_ms(value: u64) -> u64 {
    (value.max(1) / 1000).max(1)
}

fn kind_as_str(kind: ModbusReadKind) -> &'static str {
    match kind {
        ModbusReadKind::Holding => "holding",
        ModbusReadKind::Input => "input",
    }
}

async fn is_port_open(server_address: &str, timeout_ms: u64) -> bool {
    timeout(
        Duration::from_millis(timeout_ms.max(100)),
        TcpStream::connect(server_address),
    )
    .await
    .map(|result| result.is_ok())
    .unwrap_or(false)
}

fn expand_targets(targets: &[String]) -> Result<Vec<Ipv4Addr>, UaipError> {
    let mut addresses = Vec::new();
    for target in targets {
        if let Some((base, prefix)) = target.split_once('/') {
            let base_addr: Ipv4Addr = base.parse().map_err(|_| {
                UaipError::InvalidParameter(format!("invalid IPv4 CIDR target '{}'", target))
            })?;
            let prefix: u32 = prefix.parse().map_err(|_| {
                UaipError::InvalidParameter(format!("invalid IPv4 CIDR prefix '{}'", target))
            })?;
            if prefix > 32 {
                return Err(UaipError::InvalidParameter(format!(
                    "invalid IPv4 CIDR prefix '{}'",
                    target
                )));
            }
            let host_count = 1u64 << (32 - prefix);
            if host_count > 1024 {
                return Err(UaipError::InvalidParameter(format!(
                    "CIDR target '{}' expands to too many hosts",
                    target
                )));
            }
            let mask = if prefix == 0 {
                0
            } else {
                !0u32 << (32 - prefix)
            };
            let base_value = u32::from(base_addr) & mask;
            for offset in 0..host_count {
                addresses.push(Ipv4Addr::from(base_value + offset as u32));
            }
        } else {
            let address: Ipv4Addr = target.parse().map_err(|_| {
                UaipError::InvalidParameter(format!("invalid IPv4 target '{}'", target))
            })?;
            addresses.push(address);
        }
    }
    addresses.sort_unstable();
    addresses.dedup();
    Ok(addresses)
}

fn extract_json_path<'a>(
    value: &'a serde_json::Value,
    path: &str,
) -> Option<&'a serde_json::Value> {
    let mut current = value;
    for part in path.split('.') {
        match current {
            serde_json::Value::Object(map) => current = map.get(part)?,
            _ => return None,
        }
    }
    Some(current)
}

fn json_value_to_string(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::String(value) => Some(value.clone()),
        serde_json::Value::Number(value) => Some(value.to_string()),
        serde_json::Value::Bool(value) => Some(value.to_string()),
        _ => None,
    }
}

fn json_value_to_capabilities(value: &serde_json::Value) -> Vec<String> {
    match value {
        serde_json::Value::Array(items) => items.iter().filter_map(json_value_to_string).collect(),
        serde_json::Value::String(text) => text
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

fn stable_discovery_suffix(value: &str) -> String {
    let mut first = DefaultHasher::new();
    value.hash(&mut first);

    let mut second = DefaultHasher::new();
    format!("{}:uaip-discovery", value).hash(&mut second);

    format!("{:016x}{:016x}", first.finish(), second.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_targets_and_extracts_json() {
        let targets = expand_targets(&["192.168.1.10".to_string(), "192.168.1.0/30".to_string()])
            .expect("expand targets");
        assert!(targets.contains(&Ipv4Addr::new(192, 168, 1, 10)));
        assert!(targets.contains(&Ipv4Addr::new(192, 168, 1, 3)));

        let payload = serde_json::json!({
            "device": {
                "id": "sensor-1",
                "capabilities": ["temperature", "humidity"]
            }
        });
        let device_id = extract_json_path(&payload, "device.id").and_then(json_value_to_string);
        assert_eq!(device_id.as_deref(), Some("sensor-1"));
        let capabilities = extract_json_path(&payload, "device.capabilities")
            .map(json_value_to_capabilities)
            .unwrap_or_default();
        assert_eq!(capabilities.len(), 2);
    }

    #[test]
    fn validates_supported_discovery_profiles() {
        let mqtt = serde_json::json!({
            "host": "localhost",
            "port": 1883,
            "topic_patterns": ["devices/+/telemetry"],
            "payload_format": "json",
            "listen_timeout_ms": 5000
        });
        validate_profile_config(DiscoveryProtocol::Mqtt, &mqtt).expect("valid mqtt profile");

        let modbus = serde_json::json!({
            "targets": ["127.0.0.1"],
            "port": 502,
            "unit_ids": [1],
            "probe_strategy": {
                "registers": [
                    { "address": 0, "count": 2, "kind": "holding" }
                ],
                "timeout_ms": 1500,
                "max_retries": 1
            }
        });
        validate_profile_config(DiscoveryProtocol::Modbus, &modbus).expect("valid modbus profile");
    }

    #[test]
    fn rejects_invalid_or_unimplemented_discovery_profiles() {
        let invalid_mqtt = serde_json::json!({
            "host": "",
            "port": 1883,
            "topic_patterns": [],
            "payload_format": "json",
            "listen_timeout_ms": 0
        });
        assert!(validate_profile_config(DiscoveryProtocol::Mqtt, &invalid_mqtt).is_err());

        let planned = serde_json::json!({
            "seed_endpoints": ["opc.tcp://localhost:4840"]
        });
        assert!(validate_profile_config(DiscoveryProtocol::Opcua, &planned).is_err());
    }

    #[test]
    fn mqtt_candidate_mapping_prefers_identity_fields() {
        let config = MqttDiscoveryConfig {
            host: "broker.local".to_string(),
            port: 1883,
            username: None,
            password: None,
            client_id: None,
            topic_patterns: vec!["devices/+/telemetry".to_string()],
            payload_format: MqttPayloadFormat::Json,
            identity_mapping: Some(MqttIdentityMapping {
                device_id: Some("device.id".to_string()),
                name: Some("device.name".to_string()),
                manufacturer: Some("device.vendor".to_string()),
                model: Some("device.model".to_string()),
                device_type: Some("device.kind".to_string()),
                capabilities: Some("device.capabilities".to_string()),
            }),
            listen_timeout_ms: 5000,
        };

        let candidate = mqtt_message_to_candidate(
            &config,
            ObservedMqttMessage {
                topic: "devices/alpha/telemetry".to_string(),
                payload: br#"{"device":{"id":"sensor-alpha","name":"Sensor Alpha","vendor":"UAIP","model":"T-1000","kind":"sensor","capabilities":["temperature","humidity"]}}"#.to_vec(),
            },
        )
        .expect("candidate");

        assert_eq!(candidate.dedupe_key, "sensor-alpha");
        assert_eq!(candidate.display_name, "Sensor Alpha");
        assert_eq!(
            candidate
                .identity
                .get("manufacturer")
                .and_then(json_value_to_string)
                .as_deref(),
            Some("UAIP")
        );
        assert_eq!(
            candidate
                .identity
                .get("device_type")
                .and_then(json_value_to_string)
                .as_deref(),
            Some("sensor")
        );
        assert_eq!(
            candidate.capabilities,
            serde_json::json!(["temperature", "humidity"])
        );
    }

    #[test]
    fn stable_suffix_and_capability_parsing_are_deterministic() {
        let first = stable_discovery_suffix("broker:topic:sensor-alpha");
        let second = stable_discovery_suffix("broker:topic:sensor-alpha");
        let third = stable_discovery_suffix("broker:topic:sensor-beta");

        assert_eq!(first, second);
        assert_ne!(first, third);
        assert_eq!(first.len(), 32);

        let capabilities =
            json_value_to_capabilities(&serde_json::json!("temperature, humidity, telemetry"));
        assert_eq!(capabilities, vec!["temperature", "humidity", "telemetry"]);
    }

    #[test]
    fn cidr_expansion_guards_large_networks() {
        let err = expand_targets(&["10.0.0.0/20".to_string()]).expect_err("large cidr should fail");
        assert!(format!("{}", err).contains("too many hosts"));
    }
}
