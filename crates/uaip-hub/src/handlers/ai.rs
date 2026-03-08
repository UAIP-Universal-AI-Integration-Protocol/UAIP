//! AI agent, provider, tools and MCP handlers.

use axum::{
    extract::{Path, State},
    Extension, Json,
};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use std::sync::Arc;
use uaip_core::{
    ai_agent::{AgentConfig, AgentType},
    error::UaipError,
};
use uuid::Uuid;

use crate::{
    ai_runtime::{
        create_provider_config, execute_chat_completion, get_provider_config, handle_mcp_request,
        internal_tools, list_ai_sessions as list_ai_sessions_runtime, list_provider_configs,
        list_session_messages, test_provider_connection, ChatCompletionRequest,
        ChatCompletionResponse, McpRpcRequest, McpRpcResponse, NewProviderConfig,
        ProviderConfigRecord, ProviderKind, ProviderTestResponse, SessionMessageRecord,
        SessionSummary,
    },
    api::rest::{ApiResult, AppState},
    request_context::RequestContext,
};

fn require_ai_read(context: &RequestContext) -> Result<(), UaipError> {
    context.require_scope("ai", "read")
}

fn require_ai_write(context: &RequestContext) -> Result<(), UaipError> {
    context.require_scope("ai", "write")
}

fn agent_type_to_db(value: AgentType) -> &'static str {
    match value {
        AgentType::Conversational => "conversational",
        AgentType::Automation => "automation",
        AgentType::Monitoring => "monitoring",
        AgentType::Control => "control",
        AgentType::Diagnostic => "diagnostic",
        AgentType::Predictive => "predictive",
        AgentType::MultiPurpose => "multi_purpose",
        AgentType::Custom => "custom",
    }
}

fn agent_type_from_db(value: &str) -> AgentType {
    match value {
        "conversational" | "Conversational" => AgentType::Conversational,
        "automation" | "Automation" => AgentType::Automation,
        "monitoring" | "Monitoring" => AgentType::Monitoring,
        "control" | "Control" => AgentType::Control,
        "diagnostic" | "Diagnostic" => AgentType::Diagnostic,
        "predictive" | "Predictive" => AgentType::Predictive,
        "multi_purpose" | "MultiPurpose" => AgentType::MultiPurpose,
        _ => AgentType::Custom,
    }
}

fn default_scopes_for_agent_type(agent_type: AgentType) -> Vec<String> {
    match agent_type {
        AgentType::Automation | AgentType::Control | AgentType::MultiPurpose => vec![
            "ai:read".to_string(),
            "ai:write".to_string(),
            "adapter:read".to_string(),
            "adapter:write".to_string(),
            "adapter:execute".to_string(),
            "device:read".to_string(),
            "device:execute".to_string(),
            "automation:read".to_string(),
            "automation:write".to_string(),
        ],
        AgentType::Monitoring | AgentType::Predictive => vec![
            "ai:read".to_string(),
            "adapter:read".to_string(),
            "device:read".to_string(),
            "automation:read".to_string(),
        ],
        _ => vec![
            "ai:read".to_string(),
            "adapter:read".to_string(),
            "device:read".to_string(),
        ],
    }
}

fn generated_client_secret() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

fn generated_client_id(name: &str, tenant_id: Uuid) -> String {
    let slug = name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    format!("{}-{}", slug, &tenant_id.simple().to_string()[..8])
}

#[derive(Debug, Deserialize)]
pub struct RegisterAgentRequest {
    pub name: String,
    pub agent_type: AgentType,
    pub version: Option<String>,
    pub provider: Option<String>,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub scopes: Option<Vec<String>>,
    pub config: Option<AgentConfig>,
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct AgentResponse {
    pub id: Uuid,
    pub client_id: String,
    pub client_secret: String,
    pub name: String,
    pub agent_type: AgentType,
    pub version: String,
    pub provider: String,
    pub scopes: Vec<String>,
    pub config: serde_json::Value,
    pub registered_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct AgentSummary {
    pub id: Uuid,
    pub client_id: String,
    pub name: String,
    pub agent_type: AgentType,
    pub version: String,
    pub provider: String,
    pub scopes: Vec<String>,
    pub active: bool,
    pub registered_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct AgentListResponse {
    pub agents: Vec<AgentSummary>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateProviderConfigRequest {
    pub name: String,
    pub provider_kind: ProviderKind,
    pub model: String,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub api_key_env: Option<String>,
    #[serde(default)]
    pub system_prompt: Option<String>,
    #[serde(default)]
    pub headers: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub config: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub enabled: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ProviderConfigListResponse {
    pub providers: Vec<ProviderConfigRecord>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct ToolCatalogResponse {
    pub tools: Vec<crate::ai_runtime::ToolDescriptor>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateSessionRequest {
    pub agent_id: Uuid,
    #[serde(default)]
    pub provider_config_id: Option<Uuid>,
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub session_id: Uuid,
    pub agent_id: Uuid,
    pub state: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub devices: Vec<String>,
    pub title: Option<String>,
    pub provider_config_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct SessionListResponse {
    pub sessions: Vec<SessionResponse>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct AddDeviceRequest {
    pub device_id: String,
}

#[derive(Debug, Serialize)]
pub struct SuccessResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct SessionMessageListResponse {
    pub messages: Vec<SessionMessageRecord>,
    pub total: usize,
}

pub async fn register_ai_agent(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<RegisterAgentRequest>,
) -> ApiResult<Json<AgentResponse>> {
    require_ai_write(&context)?;

    if request.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter("name cannot be empty".to_string()).into());
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let client_id = request
        .client_id
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| generated_client_id(&request.name, context.tenant_id));
    let client_secret = request
        .client_secret
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(generated_client_secret);
    let scopes = request
        .scopes
        .filter(|values| !values.is_empty())
        .unwrap_or_else(|| default_scopes_for_agent_type(request.agent_type));
    let config = request.config.unwrap_or_default();
    let metadata = request.metadata.unwrap_or_else(|| serde_json::json!({}));
    let password_hash = bcrypt::hash(&client_secret, bcrypt::DEFAULT_COST)
        .map_err(|e| UaipError::InternalError(format!("failed to hash agent secret: {}", e)))?;
    let agent_id = Uuid::new_v4();
    let version = request.version.unwrap_or_else(|| "1.0.0".to_string());
    let provider = request.provider.unwrap_or_else(|| "custom".to_string());

    sqlx::query(
        "INSERT INTO ai_agents (
            id, client_id, name, client_secret_hash, scopes, created_at, active, metadata,
            agent_type, version, provider, config, tenant_id
         )
         VALUES ($1, $2, $3, $4, $5, NOW(), TRUE, $6, $7, $8, $9, $10, $11)",
    )
    .bind(agent_id)
    .bind(&client_id)
    .bind(&request.name)
    .bind(password_hash)
    .bind(&scopes)
    .bind(metadata)
    .bind(agent_type_to_db(request.agent_type))
    .bind(&version)
    .bind(&provider)
    .bind(serde_json::to_value(&config).map_err(UaipError::from)?)
    .bind(context.tenant_id)
    .execute(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to register ai agent: {}", e)))?;

    Ok(Json(AgentResponse {
        id: agent_id,
        client_id,
        client_secret,
        name: request.name,
        agent_type: request.agent_type,
        version,
        provider,
        scopes,
        config: serde_json::to_value(config).map_err(UaipError::from)?,
        registered_at: chrono::Utc::now(),
    }))
}

pub async fn list_ai_agents(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<AgentListResponse>> {
    require_ai_read(&context)?;

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let rows = sqlx::query(
        "SELECT id, client_id, name, agent_type, version, provider, scopes, active, created_at
         FROM ai_agents
         WHERE tenant_id = $1
         ORDER BY created_at DESC",
    )
    .bind(context.tenant_id)
    .fetch_all(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to list ai agents: {}", e)))?;

    let agents = rows
        .into_iter()
        .map(|row| AgentSummary {
            id: row.try_get("id").unwrap_or_default(),
            client_id: row.try_get("client_id").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
            agent_type: agent_type_from_db(
                &row.try_get::<String, _>("agent_type").unwrap_or_default(),
            ),
            version: row.try_get("version").unwrap_or_default(),
            provider: row.try_get("provider").unwrap_or_default(),
            scopes: row.try_get("scopes").unwrap_or_default(),
            active: row.try_get("active").unwrap_or(false),
            registered_at: row
                .try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")
                .unwrap_or_else(|_| chrono::Utc::now()),
        })
        .collect::<Vec<_>>();

    Ok(Json(AgentListResponse {
        total: agents.len(),
        agents,
    }))
}

pub async fn create_provider(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CreateProviderConfigRequest>,
) -> ApiResult<Json<ProviderConfigRecord>> {
    require_ai_write(&context)?;
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let provider = create_provider_config(
        db_pool,
        context.tenant_id,
        NewProviderConfig {
            name: request.name,
            provider_kind: request.provider_kind,
            model: request.model,
            base_url: request.base_url,
            api_key_env: request.api_key_env,
            system_prompt: request.system_prompt,
            headers: request.headers,
            config: request.config,
            enabled: request.enabled,
        },
    )
    .await?;

    Ok(Json(provider))
}

pub async fn list_providers(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<ProviderConfigListResponse>> {
    require_ai_read(&context)?;
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;
    let providers = list_provider_configs(db_pool, context.tenant_id).await?;
    Ok(Json(ProviderConfigListResponse {
        total: providers.len(),
        providers,
    }))
}

pub async fn test_provider(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(provider_id): Path<Uuid>,
) -> ApiResult<Json<ProviderTestResponse>> {
    require_ai_write(&context)?;
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;
    let provider = get_provider_config(db_pool, context.tenant_id, provider_id).await?;
    let result = test_provider_connection(&provider).await?;
    Ok(Json(result))
}

pub async fn list_ai_tools(
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<ToolCatalogResponse>> {
    require_ai_read(&context)?;
    let tools = internal_tools();
    Ok(Json(ToolCatalogResponse {
        total: tools.len(),
        tools,
    }))
}

pub async fn create_ai_session(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CreateSessionRequest>,
) -> ApiResult<Json<SessionResponse>> {
    require_ai_write(&context)?;

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let agent_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM ai_agents WHERE id = $1 AND tenant_id = $2 AND active = TRUE)",
    )
    .bind(request.agent_id)
    .bind(context.tenant_id)
    .fetch_one(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to validate agent: {}", e)))?;

    if !agent_exists {
        return Err(UaipError::NotFound(format!("agent '{}' not found", request.agent_id)).into());
    }

    if let Some(provider_id) = request.provider_config_id {
        let _ = get_provider_config(db_pool, context.tenant_id, provider_id).await?;
    }

    let session_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO ai_sessions (
            id, agent_id, state, started_at, last_activity_at, context_data, tenant_id, provider_config_id, title, metadata
         )
         VALUES ($1, $2, 'active', NOW(), NOW(), '{}'::jsonb, $3, $4, $5, '{}'::jsonb)",
    )
    .bind(session_id)
    .bind(request.agent_id)
    .bind(context.tenant_id)
    .bind(request.provider_config_id)
    .bind(request.title.clone())
    .execute(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to create ai session: {}", e)))?;

    Ok(Json(SessionResponse {
        session_id,
        agent_id: request.agent_id,
        state: "active".to_string(),
        started_at: chrono::Utc::now(),
        devices: Vec::new(),
        title: request.title,
        provider_config_id: request.provider_config_id,
    }))
}

pub async fn list_ai_sessions(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<SessionListResponse>> {
    require_ai_read(&context)?;
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let sessions = list_ai_sessions_runtime(db_pool, context.tenant_id).await?;
    let mut response = Vec::with_capacity(sessions.len());
    for session in sessions {
        response.push(build_session_response(db_pool, context.tenant_id, session).await?);
    }

    Ok(Json(SessionListResponse {
        total: response.len(),
        sessions: response,
    }))
}

pub async fn get_ai_session(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(session_id): Path<Uuid>,
) -> ApiResult<Json<SessionResponse>> {
    require_ai_read(&context)?;
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let session = sqlx::query_as::<_, SessionSummary>(
        "SELECT id AS session_id, agent_id, state, started_at, title, provider_config_id
         FROM ai_sessions
         WHERE id = $1 AND tenant_id = $2",
    )
    .bind(session_id)
    .bind(context.tenant_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to fetch ai session: {}", e)))?
    .ok_or_else(|| UaipError::NotFound(format!("session '{}' not found", session_id)))?;

    Ok(Json(
        build_session_response(db_pool, context.tenant_id, session).await?,
    ))
}

pub async fn get_ai_session_messages(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(session_id): Path<Uuid>,
) -> ApiResult<Json<SessionMessageListResponse>> {
    require_ai_read(&context)?;
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;
    let messages = list_session_messages(db_pool, context.tenant_id, session_id).await?;
    Ok(Json(SessionMessageListResponse {
        total: messages.len(),
        messages,
    }))
}

pub async fn add_device_to_session(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(session_id): Path<Uuid>,
    Json(request): Json<AddDeviceRequest>,
) -> ApiResult<Json<SuccessResponse>> {
    require_ai_write(&context)?;
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let device_uuid: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM devices WHERE tenant_id = $1 AND device_id = $2")
            .bind(context.tenant_id)
            .bind(&request.device_id)
            .fetch_optional(db_pool)
            .await
            .map_err(|e| UaipError::DatabaseError(format!("failed to fetch device: {}", e)))?;

    let device_uuid =
        device_uuid.ok_or_else(|| UaipError::DeviceNotFound(request.device_id.clone()))?;

    sqlx::query(
        "INSERT INTO ai_session_devices (session_id, device_id)
         VALUES ($1, $2)
         ON CONFLICT (session_id, device_id) DO NOTHING",
    )
    .bind(session_id)
    .bind(device_uuid)
    .execute(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to attach device: {}", e)))?;

    sqlx::query("UPDATE ai_sessions SET last_activity_at = NOW() WHERE id = $1 AND tenant_id = $2")
        .bind(session_id)
        .bind(context.tenant_id)
        .execute(db_pool)
        .await
        .ok();

    Ok(Json(SuccessResponse {
        success: true,
        message: format!(
            "Device {} added to session {}",
            request.device_id, session_id
        ),
    }))
}

pub async fn terminate_ai_session(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(session_id): Path<Uuid>,
) -> ApiResult<Json<SuccessResponse>> {
    require_ai_write(&context)?;
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let result = sqlx::query(
        "UPDATE ai_sessions
         SET state = 'terminated', last_activity_at = NOW()
         WHERE id = $1 AND tenant_id = $2",
    )
    .bind(session_id)
    .bind(context.tenant_id)
    .execute(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to terminate session: {}", e)))?;

    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!("session '{}' not found", session_id)).into());
    }

    Ok(Json(SuccessResponse {
        success: true,
        message: format!("Session {} terminated", session_id),
    }))
}

pub async fn send_ai_interaction(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(session_id): Path<Uuid>,
    Json(request): Json<ChatCompletionRequest>,
) -> ApiResult<Json<ChatCompletionResponse>> {
    require_ai_write(&context)?;
    let response = execute_chat_completion(&state, &context, session_id, request).await?;
    Ok(Json(response))
}

pub async fn mcp_endpoint(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<McpRpcRequest>,
) -> ApiResult<Json<McpRpcResponse>> {
    require_ai_read(&context)?;
    Ok(Json(handle_mcp_request(&state, &context, request).await))
}

async fn build_session_response(
    db_pool: &sqlx::PgPool,
    tenant_id: Uuid,
    session: SessionSummary,
) -> Result<SessionResponse, UaipError> {
    let devices = sqlx::query_scalar(
        "SELECT d.device_id
         FROM ai_session_devices map
         JOIN devices d ON d.id = map.device_id
         WHERE map.session_id = $1 AND d.tenant_id = $2
         ORDER BY d.device_id ASC",
    )
    .bind(session.session_id)
    .bind(tenant_id)
    .fetch_all(db_pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to fetch session devices: {}", e)))?;

    Ok(SessionResponse {
        session_id: session.session_id,
        agent_id: session.agent_id,
        state: session.state,
        started_at: session.started_at,
        devices,
        title: session.title,
        provider_config_id: session.provider_config_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_scopes_for_automation_agent() {
        let scopes = default_scopes_for_agent_type(AgentType::Automation);
        assert!(scopes.iter().any(|scope| scope == "ai:write"));
        assert!(scopes.iter().any(|scope| scope == "automation:write"));
    }

    #[test]
    fn test_generated_client_id_contains_tenant_suffix() {
        let tenant_id =
            Uuid::parse_str("00000000-0000-0000-0000-000000000001").expect("valid uuid");
        let client_id = generated_client_id("My Agent", tenant_id);
        assert!(client_id.contains("my-agent"));
    }

    #[test]
    fn test_agent_type_roundtrip() {
        let db = agent_type_to_db(AgentType::MultiPurpose);
        assert_eq!(agent_type_from_db(db), AgentType::MultiPurpose);
    }
}
