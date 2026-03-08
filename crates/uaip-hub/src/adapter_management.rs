use std::{collections::HashMap, sync::Arc};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uaip_adapters::managed::{
    AdapterCapability, AdapterDriver, AdapterHealthSnapshot, AdapterKind, AdapterOperationKind,
    AdapterStatus, AdapterTestResult, AmqpDriver, BacnetDriver, CanDriver, CoapDriver, GrpcDriver,
    HttpDriver, KafkaDriver, ModbusDriver, MqttDriver, OpcUaDriver, WebRtcDriver, WebSocketDriver,
};
use uaip_core::error::UaipError;
use uaip_security::encryption::EncryptionEngine;
use uuid::Uuid;

use crate::metrics::Metrics;

#[derive(Debug, Clone, Deserialize)]
pub struct AdapterInstanceUpsert {
    pub name: String,
    pub kind: AdapterKind,
    pub config_public: Value,
    #[serde(default)]
    pub config_secret: Option<Value>,
    #[serde(default)]
    pub status: Option<AdapterStatus>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExecuteAdapterOperation {
    pub operation_kind: AdapterOperationKind,
    #[serde(default)]
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdapterInstanceView {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub kind: AdapterKind,
    pub status: String,
    pub config_public: Value,
    pub has_secrets: bool,
    pub secret_fields: Vec<String>,
    pub capabilities: Vec<AdapterCapability>,
    pub last_tested_at: Option<DateTime<Utc>>,
    pub last_test_status: Option<String>,
    pub last_test_message: Option<String>,
    pub last_health_at: Option<DateTime<Utc>>,
    pub health_snapshot: Option<Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdapterOperationRunView {
    pub id: Uuid,
    pub adapter_instance_id: Uuid,
    pub operation_kind: String,
    pub request_payload: Value,
    pub response_payload: Option<Value>,
    pub status: String,
    pub error_message: Option<String>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow)]
struct AdapterInstanceRow {
    id: Uuid,
    tenant_id: Uuid,
    name: String,
    kind: String,
    status: String,
    config_public: Value,
    config_secret_encrypted: Option<String>,
    capabilities: Value,
    last_tested_at: Option<DateTime<Utc>>,
    last_test_status: Option<String>,
    last_test_message: Option<String>,
    last_health_at: Option<DateTime<Utc>>,
    health_snapshot: Option<Value>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct AdapterOperationRunRow {
    id: Uuid,
    adapter_instance_id: Uuid,
    operation_kind: String,
    request_payload: Value,
    response_payload: Option<Value>,
    status: String,
    error_message: Option<String>,
    started_at: DateTime<Utc>,
    finished_at: Option<DateTime<Utc>>,
}

fn parse_kind(raw: &str) -> Result<AdapterKind, UaipError> {
    serde_json::from_str::<AdapterKind>(&format!("\"{}\"", raw))
        .map_err(|_| UaipError::InvalidConfiguration(format!("Unknown adapter kind '{}'", raw)))
}

fn parse_capabilities(value: Value) -> Result<Vec<AdapterCapability>, UaipError> {
    serde_json::from_value(value).map_err(|e| {
        UaipError::InvalidConfiguration(format!("Invalid adapter capabilities payload: {}", e))
    })
}

fn to_instance_view(row: AdapterInstanceRow) -> Result<AdapterInstanceView, UaipError> {
    let secret_fields = masked_secret_fields(row.config_secret_encrypted.as_deref());
    Ok(AdapterInstanceView {
        id: row.id,
        tenant_id: row.tenant_id,
        name: row.name,
        kind: parse_kind(&row.kind)?,
        status: row.status,
        config_public: row.config_public,
        has_secrets: row.config_secret_encrypted.is_some(),
        secret_fields,
        capabilities: parse_capabilities(row.capabilities)?,
        last_tested_at: row.last_tested_at,
        last_test_status: row.last_test_status,
        last_test_message: row.last_test_message,
        last_health_at: row.last_health_at,
        health_snapshot: row.health_snapshot,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

fn to_operation_run_view(row: AdapterOperationRunRow) -> AdapterOperationRunView {
    AdapterOperationRunView {
        id: row.id,
        adapter_instance_id: row.adapter_instance_id,
        operation_kind: row.operation_kind,
        request_payload: row.request_payload,
        response_payload: row.response_payload,
        status: row.status,
        error_message: row.error_message,
        started_at: row.started_at,
        finished_at: row.finished_at,
    }
}

fn encode_capabilities(capabilities: &[AdapterCapability]) -> Result<Value, UaipError> {
    serde_json::to_value(capabilities).map_err(UaipError::from)
}

fn empty_object() -> Value {
    Value::Object(Default::default())
}

pub struct AdapterDriverRegistry {
    drivers: HashMap<AdapterKind, Arc<dyn AdapterDriver>>,
}

impl AdapterDriverRegistry {
    pub fn new() -> Self {
        let mut drivers: HashMap<AdapterKind, Arc<dyn AdapterDriver>> = HashMap::new();
        drivers.insert(AdapterKind::Http, Arc::new(HttpDriver));
        drivers.insert(AdapterKind::Websocket, Arc::new(WebSocketDriver));
        drivers.insert(AdapterKind::Mqtt, Arc::new(MqttDriver));
        drivers.insert(AdapterKind::Modbus, Arc::new(ModbusDriver));
        drivers.insert(AdapterKind::Opcua, Arc::new(OpcUaDriver));
        drivers.insert(AdapterKind::Webrtc, Arc::new(WebRtcDriver));
        drivers.insert(AdapterKind::Kafka, Arc::new(KafkaDriver));
        drivers.insert(AdapterKind::Amqp, Arc::new(AmqpDriver));
        drivers.insert(AdapterKind::Grpc, Arc::new(GrpcDriver));
        drivers.insert(AdapterKind::Coap, Arc::new(CoapDriver));
        drivers.insert(AdapterKind::Bacnet, Arc::new(BacnetDriver));
        drivers.insert(AdapterKind::Can, Arc::new(CanDriver));
        Self { drivers }
    }

    pub fn driver(&self, kind: AdapterKind) -> Result<Arc<dyn AdapterDriver>, UaipError> {
        self.drivers
            .get(&kind)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("No driver registered for {}", kind)))
    }
}

fn load_cipher() -> Result<EncryptionEngine, UaipError> {
    let key = std::env::var("ADAPTERS_ENCRYPTION_KEY").map_err(|_| {
        UaipError::InvalidConfiguration(
            "ADAPTERS_ENCRYPTION_KEY is required for adapter secret operations".to_string(),
        )
    })?;

    EncryptionEngine::from_base64_key(&key).map_err(|e| {
        UaipError::EncryptionError(format!("Failed to initialize adapter encryption: {}", e))
    })
}

fn encrypt_secret(secret: &Value) -> Result<Option<String>, UaipError> {
    if secret.is_null()
        || secret
            .as_object()
            .map(|obj| obj.is_empty())
            .unwrap_or(false)
    {
        return Ok(None);
    }

    let cipher = load_cipher()?;
    let plaintext = serde_json::to_string(secret)?;
    cipher
        .encrypt_to_json(plaintext.as_bytes())
        .map(Some)
        .map_err(|e| UaipError::EncryptionError(format!("Failed to encrypt adapter secret: {}", e)))
}

fn decrypt_secret(secret: Option<&str>) -> Result<Value, UaipError> {
    let Some(secret) = secret else {
        return Ok(empty_object());
    };

    let cipher = load_cipher()?;
    let bytes = cipher.decrypt_from_json(secret).map_err(|e| {
        UaipError::EncryptionError(format!("Failed to decrypt adapter secret: {}", e))
    })?;
    let plaintext = String::from_utf8(bytes)
        .map_err(|e| UaipError::EncryptionError(format!("Invalid decrypted UTF-8: {}", e)))?;
    serde_json::from_str(&plaintext)
        .map_err(|e| UaipError::EncryptionError(format!("Invalid decrypted JSON secret: {}", e)))
}

fn masked_secret_fields(secret: Option<&str>) -> Vec<String> {
    let Ok(Value::Object(secret_map)) = decrypt_secret(secret) else {
        return Vec::new();
    };

    let mut fields = secret_map.keys().cloned().collect::<Vec<_>>();
    fields.sort();
    fields
}

pub async fn list_instances(
    pool: &PgPool,
    tenant_id: Uuid,
) -> Result<Vec<AdapterInstanceView>, UaipError> {
    let rows = sqlx::query_as::<_, AdapterInstanceRow>(
        r#"
        SELECT id, tenant_id, name, kind, status, config_public, config_secret_encrypted,
               capabilities, last_tested_at, last_test_status, last_test_message,
               last_health_at, health_snapshot, created_at, updated_at
        FROM adapter_instances
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("Failed to list adapters: {}", e)))?;

    rows.into_iter().map(to_instance_view).collect()
}

async fn get_instance_row(
    pool: &PgPool,
    tenant_id: Uuid,
    adapter_id: Uuid,
) -> Result<AdapterInstanceRow, UaipError> {
    sqlx::query_as::<_, AdapterInstanceRow>(
        r#"
        SELECT id, tenant_id, name, kind, status, config_public, config_secret_encrypted,
               capabilities, last_tested_at, last_test_status, last_test_message,
               last_health_at, health_snapshot, created_at, updated_at
        FROM adapter_instances
        WHERE tenant_id = $1 AND id = $2
        "#,
    )
    .bind(tenant_id)
    .bind(adapter_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| {
        UaipError::DatabaseError(format!("Failed to fetch adapter {}: {}", adapter_id, e))
    })?
    .ok_or_else(|| UaipError::NotFound(format!("Adapter '{}' not found", adapter_id)))
}

pub async fn get_instance(
    pool: &PgPool,
    tenant_id: Uuid,
    adapter_id: Uuid,
) -> Result<AdapterInstanceView, UaipError> {
    let row = get_instance_row(pool, tenant_id, adapter_id).await?;
    to_instance_view(row)
}

pub async fn create_instance(
    pool: &PgPool,
    tenant_id: Uuid,
    request: AdapterInstanceUpsert,
) -> Result<AdapterInstanceView, UaipError> {
    if request.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter(
            "adapter name cannot be empty".to_string(),
        ));
    }

    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(request.kind)?;
    let secret = request.config_secret.unwrap_or_else(empty_object);
    driver.validate_config(&request.config_public, &secret)?;
    let capabilities = driver.capabilities();
    let encrypted_secret = encrypt_secret(&secret)?;
    let adapter_id = Uuid::new_v4();
    let status = request.status.unwrap_or(AdapterStatus::Draft);

    sqlx::query(
        r#"
        INSERT INTO adapter_instances (
            id, tenant_id, name, kind, status, config_public, config_secret_encrypted, capabilities
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(adapter_id)
    .bind(tenant_id)
    .bind(request.name)
    .bind(request.kind.as_str())
    .bind(status.as_str())
    .bind(request.config_public)
    .bind(encrypted_secret)
    .bind(encode_capabilities(&capabilities)?)
    .execute(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("Failed to create adapter: {}", e)))?;

    get_instance(pool, tenant_id, adapter_id).await
}

pub async fn list_operation_runs(
    pool: &PgPool,
    tenant_id: Uuid,
    adapter_id: Uuid,
) -> Result<Vec<AdapterOperationRunView>, UaipError> {
    get_instance_row(pool, tenant_id, adapter_id).await?;

    let rows = sqlx::query_as::<_, AdapterOperationRunRow>(
        r#"
        SELECT id, adapter_instance_id, operation_kind, request_payload, response_payload,
               status, error_message, started_at, finished_at
        FROM adapter_operation_runs
        WHERE tenant_id = $1 AND adapter_instance_id = $2
        ORDER BY started_at DESC
        "#,
    )
    .bind(tenant_id)
    .bind(adapter_id)
    .fetch_all(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("Failed to list operation runs: {}", e)))?;

    Ok(rows.into_iter().map(to_operation_run_view).collect())
}

pub async fn update_instance(
    pool: &PgPool,
    tenant_id: Uuid,
    adapter_id: Uuid,
    request: AdapterInstanceUpsert,
) -> Result<AdapterInstanceView, UaipError> {
    let existing = get_instance_row(pool, tenant_id, adapter_id).await?;
    if request.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter(
            "adapter name cannot be empty".to_string(),
        ));
    }

    let registry = AdapterDriverRegistry::new();
    let driver = registry.driver(request.kind)?;
    let secret = request.config_secret.clone().unwrap_or_else(|| {
        decrypt_secret(existing.config_secret_encrypted.as_deref())
            .unwrap_or_else(|_| empty_object())
    });
    driver.validate_config(&request.config_public, &secret)?;
    let capabilities = driver.capabilities();
    let encrypted_secret = if request.config_secret.is_some() {
        encrypt_secret(&secret)?
    } else {
        existing.config_secret_encrypted
    };
    let status = request
        .status
        .unwrap_or_else(|| match existing.status.as_str() {
            "active" => AdapterStatus::Active,
            "inactive" => AdapterStatus::Inactive,
            "error" => AdapterStatus::Error,
            _ => AdapterStatus::Draft,
        });

    sqlx::query(
        r#"
        UPDATE adapter_instances
        SET name = $3,
            kind = $4,
            status = $5,
            config_public = $6,
            config_secret_encrypted = $7,
            capabilities = $8,
            updated_at = NOW()
        WHERE tenant_id = $1 AND id = $2
        "#,
    )
    .bind(tenant_id)
    .bind(adapter_id)
    .bind(request.name)
    .bind(request.kind.as_str())
    .bind(status.as_str())
    .bind(request.config_public)
    .bind(encrypted_secret)
    .bind(encode_capabilities(&capabilities)?)
    .execute(pool)
    .await
    .map_err(|e| {
        UaipError::DatabaseError(format!("Failed to update adapter {}: {}", adapter_id, e))
    })?;

    get_instance(pool, tenant_id, adapter_id).await
}

pub async fn delete_instance(
    pool: &PgPool,
    tenant_id: Uuid,
    adapter_id: Uuid,
) -> Result<(), UaipError> {
    let result = sqlx::query("DELETE FROM adapter_instances WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(adapter_id)
        .execute(pool)
        .await
        .map_err(|e| {
            UaipError::DatabaseError(format!("Failed to delete adapter {}: {}", adapter_id, e))
        })?;

    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!(
            "Adapter '{}' not found",
            adapter_id
        )));
    }

    Ok(())
}

pub async fn test_instance(
    pool: &PgPool,
    tenant_id: Uuid,
    adapter_id: Uuid,
) -> Result<AdapterTestResult, UaipError> {
    let row = get_instance_row(pool, tenant_id, adapter_id).await?;
    let registry = AdapterDriverRegistry::new();
    let kind = parse_kind(&row.kind)?;
    let driver = registry.driver(kind)?;
    let secret = decrypt_secret(row.config_secret_encrypted.as_deref())?;
    let result = driver.test_connection(&row.config_public, &secret).await?;

    sqlx::query(
        r#"
        UPDATE adapter_instances
        SET last_tested_at = $3,
            last_test_status = $4,
            last_test_message = $5,
            updated_at = NOW()
        WHERE tenant_id = $1 AND id = $2
        "#,
    )
    .bind(tenant_id)
    .bind(adapter_id)
    .bind(result.checked_at)
    .bind(if result.success { "success" } else { "failed" })
    .bind(&result.message)
    .execute(pool)
    .await
    .map_err(|e| {
        UaipError::DatabaseError(format!("Failed to update adapter test status: {}", e))
    })?;

    Metrics::record_adapter_test(
        kind.as_str(),
        if result.success { "success" } else { "failed" },
    );

    Ok(result)
}

pub async fn refresh_health(
    pool: &PgPool,
    tenant_id: Uuid,
    adapter_id: Uuid,
) -> Result<AdapterHealthSnapshot, UaipError> {
    let row = get_instance_row(pool, tenant_id, adapter_id).await?;
    let registry = AdapterDriverRegistry::new();
    let kind = parse_kind(&row.kind)?;
    let driver = registry.driver(kind)?;
    let secret = decrypt_secret(row.config_secret_encrypted.as_deref())?;
    let health = driver.health_snapshot(&row.config_public, &secret).await?;

    sqlx::query(
        r#"
        UPDATE adapter_instances
        SET last_health_at = $3,
            health_snapshot = $4,
            updated_at = NOW()
        WHERE tenant_id = $1 AND id = $2
        "#,
    )
    .bind(tenant_id)
    .bind(adapter_id)
    .bind(health.checked_at)
    .bind(serde_json::to_value(&health)?)
    .execute(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("Failed to update adapter health: {}", e)))?;

    Ok(health)
}

pub async fn set_instance_status(
    pool: &PgPool,
    tenant_id: Uuid,
    adapter_id: Uuid,
    status: AdapterStatus,
) -> Result<AdapterInstanceView, UaipError> {
    if status == AdapterStatus::Active {
        let test = test_instance(pool, tenant_id, adapter_id).await?;
        let health = refresh_health(pool, tenant_id, adapter_id).await?;
        let effective_status = if test.success && health.status == "healthy" {
            AdapterStatus::Active
        } else {
            AdapterStatus::Error
        };
        sqlx::query(
            "UPDATE adapter_instances SET status = $3, updated_at = NOW() WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant_id)
        .bind(adapter_id)
        .bind(effective_status.as_str())
        .execute(pool)
        .await
        .map_err(|e| UaipError::DatabaseError(format!("Failed to activate adapter: {}", e)))?;
    } else {
        sqlx::query(
            "UPDATE adapter_instances SET status = $3, updated_at = NOW() WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant_id)
        .bind(adapter_id)
        .bind(status.as_str())
        .execute(pool)
        .await
        .map_err(|e| UaipError::DatabaseError(format!("Failed to update adapter status: {}", e)))?;
    }

    get_instance(pool, tenant_id, adapter_id).await
}

pub async fn execute_operation(
    pool: &PgPool,
    tenant_id: Uuid,
    adapter_id: Uuid,
    request: ExecuteAdapterOperation,
) -> Result<AdapterOperationRunView, UaipError> {
    let row = get_instance_row(pool, tenant_id, adapter_id).await?;
    let registry = AdapterDriverRegistry::new();
    let kind = parse_kind(&row.kind)?;
    let driver = registry.driver(kind)?;
    let secret = decrypt_secret(row.config_secret_encrypted.as_deref())?;
    let run_id = Uuid::new_v4();
    let now = Utc::now();
    let operation_kind = request.operation_kind.as_str().to_string();
    let payload = request.payload;

    sqlx::query(
        r#"
        INSERT INTO adapter_operation_runs (
            id, tenant_id, adapter_instance_id, operation_kind, request_payload, status, started_at
        ) VALUES ($1, $2, $3, $4, $5, 'running', $6)
        "#,
    )
    .bind(run_id)
    .bind(tenant_id)
    .bind(adapter_id)
    .bind(&operation_kind)
    .bind(&payload)
    .bind(now)
    .execute(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("Failed to create operation run: {}", e)))?;

    let outcome = driver
        .execute(
            &row.config_public,
            &secret,
            request.operation_kind,
            payload.clone(),
        )
        .await;

    match outcome {
        Ok(response_payload) => {
            sqlx::query(
                r#"
                UPDATE adapter_operation_runs
                SET status = 'succeeded', response_payload = $4, finished_at = NOW()
                WHERE tenant_id = $1 AND adapter_instance_id = $2 AND id = $3
                "#,
            )
            .bind(tenant_id)
            .bind(adapter_id)
            .bind(run_id)
            .bind(response_payload)
            .execute(pool)
            .await
            .map_err(|e| {
                UaipError::DatabaseError(format!("Failed to finalize operation run: {}", e))
            })?;
            Metrics::record_adapter_operation(kind.as_str(), &operation_kind, "succeeded");
        }
        Err(error) => {
            sqlx::query(
                r#"
                UPDATE adapter_operation_runs
                SET status = 'failed', error_message = $4, finished_at = NOW()
                WHERE tenant_id = $1 AND adapter_instance_id = $2 AND id = $3
                "#,
            )
            .bind(tenant_id)
            .bind(adapter_id)
            .bind(run_id)
            .bind(error.to_string())
            .execute(pool)
            .await
            .map_err(|e| {
                UaipError::DatabaseError(format!("Failed to record operation error: {}", e))
            })?;
            Metrics::record_adapter_operation(kind.as_str(), &operation_kind, "failed");
            return Err(error);
        }
    }

    get_operation_run(pool, tenant_id, adapter_id, run_id).await
}

pub async fn get_operation_run(
    pool: &PgPool,
    tenant_id: Uuid,
    adapter_id: Uuid,
    run_id: Uuid,
) -> Result<AdapterOperationRunView, UaipError> {
    let row = sqlx::query_as::<_, AdapterOperationRunRow>(
        r#"
        SELECT id, adapter_instance_id, operation_kind, request_payload, response_payload,
               status, error_message, started_at, finished_at
        FROM adapter_operation_runs
        WHERE tenant_id = $1 AND adapter_instance_id = $2 AND id = $3
        "#,
    )
    .bind(tenant_id)
    .bind(adapter_id)
    .bind(run_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("Failed to fetch operation run: {}", e)))?
    .ok_or_else(|| UaipError::NotFound(format!("Operation run '{}' not found", run_id)))?;

    Ok(to_operation_run_view(row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_contains_kafka() {
        let registry = AdapterDriverRegistry::new();
        assert!(registry.driver(AdapterKind::Kafka).is_ok());
        assert!(registry.driver(AdapterKind::Amqp).is_ok());
    }

    #[test]
    fn test_encrypt_secret_skips_empty_values() {
        assert!(encrypt_secret(&Value::Null).unwrap().is_none());
        assert!(encrypt_secret(&empty_object()).unwrap().is_none());
    }

    #[test]
    fn test_masked_secret_fields_returns_sorted_keys() {
        std::env::set_var(
            "ADAPTERS_ENCRYPTION_KEY",
            "MDEyMzQ1Njc4OUFCQ0RFRjAxMjM0NTY3ODlBQkNERUY=",
        );

        let encrypted = encrypt_secret(&serde_json::json!({
            "password": "secret",
            "username": "alice"
        }))
        .unwrap();

        assert_eq!(
            masked_secret_fields(encrypted.as_deref()),
            vec!["password".to_string(), "username".to_string()]
        );
    }
}
