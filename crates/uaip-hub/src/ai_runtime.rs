//! Shared AI runtime for providers, tools and MCP exposure.

use crate::{
    api::rest::AppState,
    handlers::automation::{
        evaluate_rules_internal, start_workflow_execution_internal, EvaluateRulesRequest,
    },
    request_context::RequestContext,
};
use reqwest::{
    header::{HeaderMap, HeaderName, HeaderValue, AUTHORIZATION, CONTENT_TYPE},
    Client,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Row};
use std::{collections::HashMap, sync::Arc};
use uaip_core::error::UaipError;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    Mock,
    OpenAiCompatible,
    Anthropic,
    Ollama,
}

impl ProviderKind {
    pub fn as_db_value(self) -> &'static str {
        match self {
            Self::Mock => "mock",
            Self::OpenAiCompatible => "openai_compatible",
            Self::Anthropic => "anthropic",
            Self::Ollama => "ollama",
        }
    }

    pub fn from_db_value(value: &str) -> Option<Self> {
        match value {
            "mock" => Some(Self::Mock),
            "openai_compatible" | "openai" => Some(Self::OpenAiCompatible),
            "anthropic" => Some(Self::Anthropic),
            "ollama" => Some(Self::Ollama),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDescriptor {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutedToolCall {
    pub name: String,
    pub arguments: serde_json::Value,
    pub result: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCompletionRequest {
    pub content: String,
    #[serde(default)]
    pub provider_config_id: Option<Uuid>,
    #[serde(default)]
    pub system_prompt: Option<String>,
    #[serde(default)]
    pub enable_tools: Option<bool>,
    #[serde(default)]
    pub max_tool_rounds: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCompletionResponse {
    pub session_id: Uuid,
    pub assistant_message_id: Uuid,
    pub provider_config_id: Uuid,
    pub provider_kind: ProviderKind,
    pub model: String,
    pub reply: String,
    #[serde(default)]
    pub tool_results: Vec<ExecutedToolCall>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProviderConfigRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub provider_kind: String,
    pub base_url: Option<String>,
    pub model: String,
    pub api_key_env: Option<String>,
    pub system_prompt: Option<String>,
    pub headers: serde_json::Value,
    pub config: serde_json::Value,
    pub enabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewProviderConfig {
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
    pub headers: HashMap<String, String>,
    #[serde(default)]
    pub config: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderTestResponse {
    pub provider_config_id: Uuid,
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SessionSummary {
    pub session_id: Uuid,
    pub agent_id: Uuid,
    pub state: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub title: Option<String>,
    pub provider_config_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SessionMessageRecord {
    pub id: Uuid,
    pub session_id: Uuid,
    pub role: String,
    pub content: String,
    pub tool_name: Option<String>,
    pub tool_calls: Option<serde_json::Value>,
    pub tool_results: Option<serde_json::Value>,
    pub provider_response: Option<serde_json::Value>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpRpcRequest {
    pub jsonrpc: String,
    pub id: Option<serde_json::Value>,
    pub method: String,
    #[serde(default)]
    pub params: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpRpcResponse {
    pub jsonrpc: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<McpRpcError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpRpcError {
    pub code: i64,
    pub message: String,
}

#[derive(Debug, Deserialize, FromRow)]
struct SessionRecord {
    id: Uuid,
    agent_id: Uuid,
    provider_config_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
struct StructuredAssistantResponse {
    #[serde(default)]
    reply: Option<String>,
    #[serde(default)]
    tool_calls: Vec<ToolCallRequest>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct ToolCallRequest {
    name: String,
    #[serde(default)]
    arguments: serde_json::Value,
}

#[derive(Debug, Clone)]
struct ProviderMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OpenAiChatResponse {
    choices: Vec<OpenAiChoice>,
}

#[derive(Debug, Deserialize)]
struct OpenAiChoice {
    message: OpenAiMessage,
}

#[derive(Debug, Deserialize)]
struct OpenAiMessage {
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AnthropicResponse {
    content: Vec<AnthropicContent>,
}

#[derive(Debug, Deserialize)]
struct AnthropicContent {
    #[serde(rename = "type")]
    content_type: String,
    text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    message: OllamaMessage,
}

#[derive(Debug, Deserialize)]
struct OllamaMessage {
    content: String,
}

pub async fn create_provider_config(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    input: NewProviderConfig,
) -> Result<ProviderConfigRecord, UaipError> {
    if input.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter(
            "provider name cannot be empty".to_string(),
        ));
    }
    if input.model.trim().is_empty() {
        return Err(UaipError::InvalidParameter(
            "provider model cannot be empty".to_string(),
        ));
    }

    let headers = serde_json::to_value(input.headers)
        .map_err(|e| UaipError::InvalidParameter(format!("invalid headers: {}", e)))?;
    let config = serde_json::to_value(input.config)
        .map_err(|e| UaipError::InvalidParameter(format!("invalid config: {}", e)))?;

    sqlx::query_as::<_, ProviderConfigRecord>(
        "INSERT INTO ai_provider_configs (
            id, tenant_id, name, provider_kind, base_url, model, api_key_env,
            system_prompt, headers, config, enabled
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING id, tenant_id, name, provider_kind, base_url, model, api_key_env,
                   system_prompt, headers, config, enabled, created_at, updated_at",
    )
    .bind(Uuid::new_v4())
    .bind(tenant_id)
    .bind(input.name.trim())
    .bind(input.provider_kind.as_db_value())
    .bind(input.base_url)
    .bind(input.model.trim())
    .bind(input.api_key_env)
    .bind(input.system_prompt)
    .bind(headers)
    .bind(config)
    .bind(input.enabled.unwrap_or(true))
    .fetch_one(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to create provider config: {}", e)))
}

pub async fn list_provider_configs(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
) -> Result<Vec<ProviderConfigRecord>, UaipError> {
    sqlx::query_as::<_, ProviderConfigRecord>(
        "SELECT id, tenant_id, name, provider_kind, base_url, model, api_key_env,
                system_prompt, headers, config, enabled, created_at, updated_at
         FROM ai_provider_configs
         WHERE tenant_id = $1
         ORDER BY created_at DESC",
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to list provider configs: {}", e)))
}

pub async fn get_provider_config(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    provider_config_id: Uuid,
) -> Result<ProviderConfigRecord, UaipError> {
    sqlx::query_as::<_, ProviderConfigRecord>(
        "SELECT id, tenant_id, name, provider_kind, base_url, model, api_key_env,
                system_prompt, headers, config, enabled, created_at, updated_at
         FROM ai_provider_configs
         WHERE id = $1 AND tenant_id = $2",
    )
    .bind(provider_config_id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to fetch provider config: {}", e)))?
    .ok_or_else(|| {
        UaipError::NotFound(format!(
            "provider config '{}' not found",
            provider_config_id
        ))
    })
}

pub async fn list_ai_sessions(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
) -> Result<Vec<SessionSummary>, UaipError> {
    sqlx::query_as::<_, SessionSummary>(
        "SELECT id AS session_id, agent_id, state, started_at, title, provider_config_id
         FROM ai_sessions
         WHERE tenant_id = $1
         ORDER BY started_at DESC",
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to list ai sessions: {}", e)))
}

pub async fn list_session_messages(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    session_id: Uuid,
) -> Result<Vec<SessionMessageRecord>, UaipError> {
    sqlx::query_as::<_, SessionMessageRecord>(
        "SELECT id, session_id, role, content, tool_name, tool_calls, tool_results, provider_response, created_at
         FROM ai_session_messages
         WHERE tenant_id = $1 AND session_id = $2
         ORDER BY created_at ASC",
    )
    .bind(tenant_id)
    .bind(session_id)
    .fetch_all(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to list session messages: {}", e)))
}

pub fn internal_tools() -> Vec<ToolDescriptor> {
    vec![
        ToolDescriptor {
            name: "list_devices".to_string(),
            description: "List tenant devices with optional status filter and limit.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "status": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100 }
                }
            }),
        },
        ToolDescriptor {
            name: "get_device".to_string(),
            description: "Fetch a single device by external device_id.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "required": ["device_id"],
                "properties": {
                    "device_id": { "type": "string" }
                }
            }),
        },
        ToolDescriptor {
            name: "get_device_telemetry".to_string(),
            description: "Return recent telemetry points for one device.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "required": ["device_id"],
                "properties": {
                    "device_id": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 200 }
                }
            }),
        },
        ToolDescriptor {
            name: "send_device_command".to_string(),
            description: "Queue a command to a device.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "required": ["device_id", "action"],
                "properties": {
                    "device_id": { "type": "string" },
                    "action": { "type": "string" },
                    "priority": { "type": "string" },
                    "parameters": { "type": "object" }
                }
            }),
        },
        ToolDescriptor {
            name: "list_rules".to_string(),
            description: "List automation rules in the tenant.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {}
            }),
        },
        ToolDescriptor {
            name: "evaluate_rules".to_string(),
            description: "Evaluate automation rules using telemetry and optional device state."
                .to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "telemetry": { "type": "object" },
                    "device_states": { "type": "object" },
                    "execute_actions": { "type": "boolean" }
                }
            }),
        },
        ToolDescriptor {
            name: "start_workflow".to_string(),
            description: "Start a workflow execution for a tenant workflow.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "required": ["workflow_id"],
                "properties": {
                    "workflow_id": { "type": "string" },
                    "input": { "type": "object" },
                    "auto_run": { "type": "boolean" },
                    "max_steps": { "type": "integer", "minimum": 1, "maximum": 500 }
                }
            }),
        },
    ]
}

pub async fn execute_internal_tool(
    state: &Arc<AppState>,
    context: &RequestContext,
    name: &str,
    arguments: serde_json::Value,
) -> Result<serde_json::Value, UaipError> {
    match name {
        "list_devices" => tool_list_devices(state, context, arguments).await,
        "get_device" => tool_get_device(state, context, arguments).await,
        "get_device_telemetry" => tool_get_device_telemetry(state, context, arguments).await,
        "send_device_command" => tool_send_device_command(state, context, arguments).await,
        "list_rules" => tool_list_rules(state, context).await,
        "evaluate_rules" => tool_evaluate_rules(state, context, arguments).await,
        "start_workflow" => tool_start_workflow(state, context, arguments).await,
        _ => Err(UaipError::NotFound(format!("tool '{}' not found", name))),
    }
}

pub async fn test_provider_connection(
    provider: &ProviderConfigRecord,
) -> Result<ProviderTestResponse, UaipError> {
    let text = invoke_provider(
        provider,
        vec![ProviderMessage {
            role: "user".to_string(),
            content: "Return a short JSON object with a reply field set to ok.".to_string(),
        }],
    )
    .await?;

    Ok(ProviderTestResponse {
        provider_config_id: provider.id,
        success: true,
        message: format!("Provider responded successfully: {}", truncate(&text, 120)),
    })
}

pub async fn execute_chat_completion(
    state: &Arc<AppState>,
    context: &RequestContext,
    session_id: Uuid,
    request: ChatCompletionRequest,
) -> Result<ChatCompletionResponse, UaipError> {
    let pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let session = sqlx::query_as::<_, SessionRecord>(
        "SELECT id, agent_id, provider_config_id
         FROM ai_sessions
         WHERE id = $1 AND tenant_id = $2",
    )
    .bind(session_id)
    .bind(context.tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to load ai session: {}", e)))?
    .ok_or_else(|| UaipError::NotFound(format!("session '{}' not found", session_id)))?;

    let provider = resolve_provider_for_turn(
        pool,
        context.tenant_id,
        &session,
        request.provider_config_id,
    )
    .await?;

    persist_message(
        pool,
        context.tenant_id,
        session_id,
        "user",
        &request.content,
        None,
        None,
        None,
        None,
    )
    .await?;

    let history = list_session_messages(pool, context.tenant_id, session_id).await?;
    let tools_enabled = request.enable_tools.unwrap_or(true);
    let tools = if tools_enabled {
        internal_tools()
    } else {
        Vec::new()
    };
    let system_prompt = merge_system_prompt(provider.system_prompt.clone(), request.system_prompt);

    let first_output = invoke_provider(
        &provider,
        build_provider_messages(&history, system_prompt.as_deref(), &tools),
    )
    .await?;

    let parsed = parse_assistant_output(&first_output);
    let max_tool_rounds = request.max_tool_rounds.unwrap_or(1).max(1);

    let mut executed_tools = Vec::new();
    let mut assistant_reply = parsed.reply.unwrap_or_default();
    let mut current_tool_calls = parsed.tool_calls;

    for _ in 0..max_tool_rounds {
        if current_tool_calls.is_empty() {
            break;
        }

        persist_message(
            pool,
            context.tenant_id,
            session_id,
            "assistant",
            &assistant_reply,
            None,
            Some(&serde_json::to_value(&current_tool_calls)?),
            None,
            Some(&serde_json::json!({ "raw_text": first_output })),
        )
        .await?;

        for call in &current_tool_calls {
            let result =
                execute_internal_tool(state, context, &call.name, call.arguments.clone()).await?;
            executed_tools.push(ExecutedToolCall {
                name: call.name.clone(),
                arguments: call.arguments.clone(),
                result: result.clone(),
            });

            let tool_content =
                serde_json::to_string_pretty(&result).unwrap_or_else(|_| result.to_string());
            persist_message(
                pool,
                context.tenant_id,
                session_id,
                "tool",
                &tool_content,
                Some(&call.name),
                None,
                Some(&result),
                Some(&serde_json::json!({ "arguments": call.arguments.clone() })),
            )
            .await?;
        }

        let updated_history = list_session_messages(pool, context.tenant_id, session_id).await?;
        let follow_up_output = invoke_provider(
            &provider,
            build_provider_messages(&updated_history, system_prompt.as_deref(), &tools),
        )
        .await?;
        let follow_up = parse_assistant_output(&follow_up_output);
        assistant_reply = follow_up.reply.unwrap_or_else(|| follow_up_output.clone());
        current_tool_calls = follow_up.tool_calls;

        if current_tool_calls.is_empty() {
            break;
        }
    }

    let assistant_message_id = persist_message(
        pool,
        context.tenant_id,
        session_id,
        "assistant",
        &assistant_reply,
        None,
        None,
        None,
        Some(&serde_json::json!({
            "provider_kind": provider.provider_kind,
            "model": provider.model
        })),
    )
    .await?;

    sqlx::query(
        "UPDATE ai_sessions
         SET last_activity_at = NOW(), provider_config_id = COALESCE(provider_config_id, $1)
         WHERE id = $2 AND tenant_id = $3",
    )
    .bind(provider.id)
    .bind(session.id)
    .bind(context.tenant_id)
    .execute(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to update ai session: {}", e)))?;

    let _ = session.agent_id;

    Ok(ChatCompletionResponse {
        session_id,
        assistant_message_id,
        provider_config_id: provider.id,
        provider_kind: provider.provider_kind_enum()?,
        model: provider.model.clone(),
        reply: assistant_reply,
        tool_results: executed_tools,
    })
}

pub async fn handle_mcp_request(
    state: &Arc<AppState>,
    context: &RequestContext,
    request: McpRpcRequest,
) -> McpRpcResponse {
    let response_id = request.id.clone();

    let outcome = async {
        match request.method.as_str() {
            "initialize" => Ok(serde_json::json!({
                "protocolVersion": "2025-01-01",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "uaip-hub",
                    "version": env!("CARGO_PKG_VERSION")
                }
            })),
            "ping" => Ok(serde_json::json!({ "pong": true })),
            "tools/list" => Ok(serde_json::json!({
                "tools": internal_tools().into_iter().map(|tool| serde_json::json!({
                    "name": tool.name,
                    "description": tool.description,
                    "inputSchema": tool.input_schema
                })).collect::<Vec<_>>()
            })),
            "tools/call" => {
                let params = request.params.unwrap_or_else(|| serde_json::json!({}));
                let name = params
                    .get("name")
                    .and_then(|value| value.as_str())
                    .ok_or_else(|| {
                        UaipError::InvalidParameter("tools/call requires name".to_string())
                    })?;
                let arguments = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| serde_json::json!({}));
                let result = execute_internal_tool(state, context, name, arguments).await?;
                Ok(serde_json::json!({
                    "content": [
                        {
                            "type": "json",
                            "json": result
                        }
                    ]
                }))
            }
            _ => Err(UaipError::NotFound(format!(
                "unsupported MCP method '{}'",
                request.method
            ))),
        }
    }
    .await;

    match outcome {
        Ok(result) => McpRpcResponse {
            jsonrpc: "2.0",
            id: response_id,
            result: Some(result),
            error: None,
        },
        Err(error) => McpRpcResponse {
            jsonrpc: "2.0",
            id: response_id,
            result: None,
            error: Some(McpRpcError {
                code: -32000,
                message: error.to_string(),
            }),
        },
    }
}

async fn resolve_provider_for_turn(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    session: &SessionRecord,
    requested_provider_id: Option<Uuid>,
) -> Result<ProviderConfigRecord, UaipError> {
    if let Some(provider_id) = requested_provider_id.or(session.provider_config_id) {
        return get_provider_config(pool, tenant_id, provider_id).await;
    }

    sqlx::query_as::<_, ProviderConfigRecord>(
        "SELECT id, tenant_id, name, provider_kind, base_url, model, api_key_env,
                system_prompt, headers, config, enabled, created_at, updated_at
         FROM ai_provider_configs
         WHERE tenant_id = $1 AND enabled = TRUE
         ORDER BY created_at ASC
         LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to resolve provider config: {}", e)))?
    .ok_or_else(|| UaipError::NotFound("no enabled provider config found for tenant".to_string()))
}

async fn persist_message(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    session_id: Uuid,
    role: &str,
    content: &str,
    tool_name: Option<&str>,
    tool_calls: Option<&serde_json::Value>,
    tool_results: Option<&serde_json::Value>,
    provider_response: Option<&serde_json::Value>,
) -> Result<Uuid, UaipError> {
    let message_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO ai_session_messages (
            id, tenant_id, session_id, role, content, tool_name, tool_calls, tool_results, provider_response
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(message_id)
    .bind(tenant_id)
    .bind(session_id)
    .bind(role)
    .bind(content)
    .bind(tool_name)
    .bind(tool_calls)
    .bind(tool_results)
    .bind(provider_response)
    .execute(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to persist session message: {}", e)))?;

    Ok(message_id)
}

fn merge_system_prompt(
    provider_prompt: Option<String>,
    request_prompt: Option<String>,
) -> Option<String> {
    match (provider_prompt, request_prompt) {
        (Some(base), Some(override_prompt)) if !override_prompt.trim().is_empty() => {
            Some(format!("{}\n\n{}", base.trim(), override_prompt.trim()))
        }
        (None, Some(prompt)) if !prompt.trim().is_empty() => Some(prompt),
        (Some(base), _) => Some(base),
        _ => None,
    }
}

fn build_provider_messages(
    history: &[SessionMessageRecord],
    system_prompt: Option<&str>,
    tools: &[ToolDescriptor],
) -> Vec<ProviderMessage> {
    let mut messages = Vec::new();

    if let Some(prompt) = system_prompt {
        messages.push(ProviderMessage {
            role: "system".to_string(),
            content: prompt.to_string(),
        });
    }

    if !tools.is_empty() {
        messages.push(ProviderMessage {
            role: "system".to_string(),
            content: format!(
                "You can use tools. When a tool is needed, respond with strict JSON only using this schema: {{\"reply\":\"optional text\",\"tool_calls\":[{{\"name\":\"tool_name\",\"arguments\":{{}}}}]}}. Available tools: {}. If no tool is needed, respond with JSON {{\"reply\":\"...\",\"tool_calls\":[]}}.",
                serde_json::to_string(tools).unwrap_or_else(|_| "[]".to_string())
            ),
        });
    }

    for message in history {
        let content = if message.role == "tool" {
            match (&message.tool_name, &message.tool_results) {
                (Some(name), Some(result)) => format!("Tool '{}' result: {}", name, result),
                (Some(name), None) => format!("Tool '{}' result: {}", name, message.content),
                _ => message.content.clone(),
            }
        } else {
            message.content.clone()
        };

        messages.push(ProviderMessage {
            role: message.role.clone(),
            content,
        });
    }

    messages
}

fn parse_assistant_output(text: &str) -> StructuredAssistantResponse {
    serde_json::from_str::<StructuredAssistantResponse>(text).unwrap_or_else(|_| {
        StructuredAssistantResponse {
            reply: Some(text.to_string()),
            tool_calls: Vec::new(),
        }
    })
}

async fn invoke_provider(
    provider: &ProviderConfigRecord,
    messages: Vec<ProviderMessage>,
) -> Result<String, UaipError> {
    match provider.provider_kind_enum()? {
        ProviderKind::Mock => invoke_mock_provider(messages).await,
        ProviderKind::OpenAiCompatible => invoke_openai_compatible(provider, messages).await,
        ProviderKind::Anthropic => invoke_anthropic(provider, messages).await,
        ProviderKind::Ollama => invoke_ollama(provider, messages).await,
    }
}

async fn invoke_mock_provider(messages: Vec<ProviderMessage>) -> Result<String, UaipError> {
    let latest = messages
        .iter()
        .rev()
        .find(|message| message.role == "user")
        .map(|message| message.content.to_lowercase())
        .unwrap_or_default();

    if latest.contains("list devices") {
        return Ok(serde_json::json!({
            "reply": "I will inspect the tenant devices first.",
            "tool_calls": [
                {
                    "name": "list_devices",
                    "arguments": { "limit": 10 }
                }
            ]
        })
        .to_string());
    }

    Ok(serde_json::json!({
        "reply": format!("Mock provider response: {}", truncate(&latest, 120)),
        "tool_calls": []
    })
    .to_string())
}

async fn invoke_openai_compatible(
    provider: &ProviderConfigRecord,
    messages: Vec<ProviderMessage>,
) -> Result<String, UaipError> {
    let client = Client::new();
    let url = format!(
        "{}/v1/chat/completions",
        provider
            .base_url
            .clone()
            .unwrap_or_else(|| "https://api.openai.com".to_string())
            .trim_end_matches('/')
    );
    let response = client
        .post(url)
        .headers(build_headers(provider)?)
        .json(&serde_json::json!({
            "model": provider.model,
            "messages": messages.into_iter().map(|message| serde_json::json!({
                "role": message.role,
                "content": message.content
            })).collect::<Vec<_>>(),
            "temperature": provider.config.get("temperature").cloned().unwrap_or_else(|| serde_json::json!(0.2))
        }))
        .send()
        .await
        .map_err(|e| UaipError::ConnectionError(format!("provider request failed: {}", e)))?;

    let status = response.status();
    let payload = response
        .json::<OpenAiChatResponse>()
        .await
        .map_err(|e| UaipError::InvalidMessage(format!("invalid provider response: {}", e)))?;

    payload
        .choices
        .into_iter()
        .find_map(|choice| choice.message.content)
        .ok_or_else(|| {
            UaipError::InvalidMessage(format!("provider returned no content ({})", status))
        })
}

async fn invoke_anthropic(
    provider: &ProviderConfigRecord,
    messages: Vec<ProviderMessage>,
) -> Result<String, UaipError> {
    let client = Client::new();
    let url = format!(
        "{}/v1/messages",
        provider
            .base_url
            .clone()
            .unwrap_or_else(|| "https://api.anthropic.com".to_string())
            .trim_end_matches('/')
    );

    let mut headers = build_headers(provider)?;
    headers.insert(
        HeaderName::from_static("anthropic-version"),
        HeaderValue::from_static("2023-06-01"),
    );

    let system = messages
        .iter()
        .filter(|message| message.role == "system")
        .map(|message| message.content.clone())
        .collect::<Vec<_>>()
        .join("\n\n");
    let payload_messages = messages
        .into_iter()
        .filter(|message| message.role != "system")
        .map(|message| {
            serde_json::json!({
                "role": if message.role == "assistant" { "assistant" } else { "user" },
                "content": message.content
            })
        })
        .collect::<Vec<_>>();

    let response = client
        .post(url)
        .headers(headers)
        .json(&serde_json::json!({
            "model": provider.model,
            "max_tokens": provider.config.get("max_tokens").cloned().unwrap_or_else(|| serde_json::json!(1024)),
            "system": system,
            "messages": payload_messages
        }))
        .send()
        .await
        .map_err(|e| UaipError::ConnectionError(format!("provider request failed: {}", e)))?;

    let status = response.status();
    let payload = response
        .json::<AnthropicResponse>()
        .await
        .map_err(|e| UaipError::InvalidMessage(format!("invalid provider response: {}", e)))?;

    payload
        .content
        .into_iter()
        .find(|block| block.content_type == "text")
        .and_then(|block| block.text)
        .ok_or_else(|| UaipError::InvalidMessage(format!("provider returned no text ({})", status)))
}

async fn invoke_ollama(
    provider: &ProviderConfigRecord,
    messages: Vec<ProviderMessage>,
) -> Result<String, UaipError> {
    let client = Client::new();
    let url = format!(
        "{}/api/chat",
        provider
            .base_url
            .clone()
            .unwrap_or_else(|| "http://127.0.0.1:11434".to_string())
            .trim_end_matches('/')
    );

    let response = client
        .post(url)
        .headers(build_headers(provider)?)
        .json(&serde_json::json!({
            "model": provider.model,
            "stream": false,
            "messages": messages.into_iter().map(|message| serde_json::json!({
                "role": if message.role == "tool" { "assistant" } else { &message.role },
                "content": message.content
            })).collect::<Vec<_>>()
        }))
        .send()
        .await
        .map_err(|e| UaipError::ConnectionError(format!("provider request failed: {}", e)))?;

    let payload = response
        .json::<OllamaResponse>()
        .await
        .map_err(|e| UaipError::InvalidMessage(format!("invalid provider response: {}", e)))?;
    Ok(payload.message.content)
}

fn build_headers(provider: &ProviderConfigRecord) -> Result<HeaderMap, UaipError> {
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

    if let Some(api_key_env) = provider.api_key_env.as_deref() {
        let api_key = std::env::var(api_key_env).map_err(|_| {
            UaipError::InvalidConfiguration(format!(
                "provider api_key_env '{}' is not set in environment",
                api_key_env
            ))
        })?;
        let auth_value = format!("Bearer {}", api_key);
        let header_value = HeaderValue::from_str(&auth_value)
            .map_err(|e| UaipError::InvalidConfiguration(format!("invalid auth header: {}", e)))?;
        headers.insert(AUTHORIZATION, header_value);
    }

    if let Some(map) = provider.headers.as_object() {
        for (key, value) in map {
            let header_name = HeaderName::from_bytes(key.as_bytes()).map_err(|e| {
                UaipError::InvalidConfiguration(format!("invalid header name '{}': {}", key, e))
            })?;
            let value = value.as_str().ok_or_else(|| {
                UaipError::InvalidConfiguration(format!("header '{}' must be a string", key))
            })?;
            let header_value = HeaderValue::from_str(value).map_err(|e| {
                UaipError::InvalidConfiguration(format!("invalid header '{}': {}", key, e))
            })?;
            headers.insert(header_name, header_value);
        }
    }

    Ok(headers)
}

async fn tool_list_devices(
    state: &Arc<AppState>,
    context: &RequestContext,
    arguments: serde_json::Value,
) -> Result<serde_json::Value, UaipError> {
    context.require_scope("device", "read")?;
    let pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let limit = arguments
        .get("limit")
        .and_then(|value| value.as_i64())
        .unwrap_or(25)
        .clamp(1, 100);
    let status = arguments.get("status").and_then(|value| value.as_str());

    let rows = if let Some(status_filter) = status {
        sqlx::query(
            "SELECT device_id, manufacturer, model, status, last_seen
             FROM devices
             WHERE tenant_id = $1 AND status = $2
             ORDER BY registered_at DESC
             LIMIT $3",
        )
        .bind(context.tenant_id)
        .bind(status_filter)
        .bind(limit)
        .fetch_all(pool)
        .await
    } else {
        sqlx::query(
            "SELECT device_id, manufacturer, model, status, last_seen
             FROM devices
             WHERE tenant_id = $1
             ORDER BY registered_at DESC
             LIMIT $2",
        )
        .bind(context.tenant_id)
        .bind(limit)
        .fetch_all(pool)
        .await
    }
    .map_err(|e| UaipError::DatabaseError(format!("failed to list devices: {}", e)))?;

    let devices = rows
        .into_iter()
        .map(|row| {
            serde_json::json!({
                "device_id": row.try_get::<String, _>("device_id").unwrap_or_default(),
                "manufacturer": row.try_get::<String, _>("manufacturer").unwrap_or_default(),
                "model": row.try_get::<String, _>("model").unwrap_or_default(),
                "status": row.try_get::<String, _>("status").unwrap_or_default(),
                "last_seen": row.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("last_seen").ok().flatten().map(|value| value.to_rfc3339())
            })
        })
        .collect::<Vec<_>>();

    Ok(serde_json::json!({ "devices": devices, "total": devices.len() }))
}

async fn tool_get_device(
    state: &Arc<AppState>,
    context: &RequestContext,
    arguments: serde_json::Value,
) -> Result<serde_json::Value, UaipError> {
    context.require_scope("device", "read")?;
    let device_id = arguments
        .get("device_id")
        .and_then(|value| value.as_str())
        .ok_or_else(|| UaipError::InvalidParameter("get_device requires device_id".to_string()))?;
    let pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let row = sqlx::query(
        "SELECT device_id, manufacturer, model, firmware_version, status, capabilities, metadata, configuration, last_seen
         FROM devices
         WHERE tenant_id = $1 AND device_id = $2",
    )
    .bind(context.tenant_id)
    .bind(device_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to fetch device: {}", e)))?
    .ok_or_else(|| UaipError::DeviceNotFound(device_id.to_string()))?;

    Ok(serde_json::json!({
        "device_id": row.try_get::<String, _>("device_id").unwrap_or_default(),
        "manufacturer": row.try_get::<String, _>("manufacturer").unwrap_or_default(),
        "model": row.try_get::<String, _>("model").unwrap_or_default(),
        "firmware_version": row.try_get::<String, _>("firmware_version").unwrap_or_default(),
        "status": row.try_get::<String, _>("status").unwrap_or_default(),
        "capabilities": row.try_get::<serde_json::Value, _>("capabilities").unwrap_or_else(|_| serde_json::json!([])),
        "metadata": row.try_get::<serde_json::Value, _>("metadata").unwrap_or_else(|_| serde_json::json!({})),
        "configuration": row.try_get::<serde_json::Value, _>("configuration").unwrap_or_else(|_| serde_json::json!({})),
        "last_seen": row.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("last_seen").ok().flatten().map(|value| value.to_rfc3339())
    }))
}

async fn tool_get_device_telemetry(
    state: &Arc<AppState>,
    context: &RequestContext,
    arguments: serde_json::Value,
) -> Result<serde_json::Value, UaipError> {
    context.require_scope("device", "read")?;
    let device_id = arguments
        .get("device_id")
        .and_then(|value| value.as_str())
        .ok_or_else(|| {
            UaipError::InvalidParameter("get_device_telemetry requires device_id".to_string())
        })?;
    let limit = arguments
        .get("limit")
        .and_then(|value| value.as_i64())
        .unwrap_or(25)
        .clamp(1, 200);
    let pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let rows = sqlx::query(
        "SELECT created_at, payload
         FROM message_log
         WHERE tenant_id = $1 AND sender_id = $2 AND action = 'telemetry'
         ORDER BY created_at DESC
         LIMIT $3",
    )
    .bind(context.tenant_id)
    .bind(device_id)
    .bind(limit)
    .fetch_all(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to fetch telemetry: {}", e)))?;

    let points = rows
        .into_iter()
        .map(|row| {
            serde_json::json!({
                "timestamp": row.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at").map(|value| value.to_rfc3339()).unwrap_or_default(),
                "payload": row.try_get::<serde_json::Value, _>("payload").unwrap_or_else(|_| serde_json::json!({}))
            })
        })
        .collect::<Vec<_>>();

    Ok(serde_json::json!({
        "device_id": device_id,
        "points": points
    }))
}

async fn tool_send_device_command(
    state: &Arc<AppState>,
    context: &RequestContext,
    arguments: serde_json::Value,
) -> Result<serde_json::Value, UaipError> {
    context.require_scope("device", "execute")?;
    let device_id = arguments
        .get("device_id")
        .and_then(|value| value.as_str())
        .ok_or_else(|| {
            UaipError::InvalidParameter("send_device_command requires device_id".to_string())
        })?;
    let action = arguments
        .get("action")
        .and_then(|value| value.as_str())
        .ok_or_else(|| {
            UaipError::InvalidParameter("send_device_command requires action".to_string())
        })?;

    let priority = arguments
        .get("priority")
        .and_then(|value| value.as_str())
        .unwrap_or("normal");
    let payload = arguments
        .get("parameters")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));

    let pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM devices WHERE tenant_id = $1 AND device_id = $2)",
    )
    .bind(context.tenant_id)
    .bind(device_id)
    .fetch_one(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to validate device: {}", e)))?;

    if !exists {
        return Err(UaipError::DeviceNotFound(device_id.to_string()));
    }

    let message_id = format!("msg_{}", Uuid::new_v4());
    let correlation_id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO message_log (
            id, tenant_id, message_id, correlation_id, sender_id, recipient_id,
            action, qos_level, priority, status, payload
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(Uuid::new_v4())
    .bind(context.tenant_id)
    .bind(&message_id)
    .bind(&correlation_id)
    .bind(&context.subject_id)
    .bind(device_id)
    .bind(action)
    .bind(1_i16)
    .bind(priority)
    .bind("queued")
    .bind(payload)
    .execute(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to queue command: {}", e)))?;

    Ok(serde_json::json!({
        "message_id": message_id,
        "status": "queued",
        "recipient_id": device_id,
        "action": action
    }))
}

async fn tool_list_rules(
    state: &Arc<AppState>,
    context: &RequestContext,
) -> Result<serde_json::Value, UaipError> {
    context.require_scope("automation", "read")?;
    let pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let rows = sqlx::query(
        "SELECT id, name, enabled, priority, execution_count, updated_at
         FROM orchestration_rules
         WHERE tenant_id = $1
         ORDER BY updated_at DESC",
    )
    .bind(context.tenant_id)
    .fetch_all(pool)
    .await
    .map_err(|e| UaipError::DatabaseError(format!("failed to list rules: {}", e)))?;

    let rules = rows
        .into_iter()
        .map(|row| {
            serde_json::json!({
                "id": row.try_get::<Uuid, _>("id").map(|value| value.to_string()).unwrap_or_default(),
                "name": row.try_get::<String, _>("name").unwrap_or_default(),
                "enabled": row.try_get::<bool, _>("enabled").unwrap_or(false),
                "priority": row.try_get::<i32, _>("priority").unwrap_or_default(),
                "execution_count": row.try_get::<i64, _>("execution_count").unwrap_or_default(),
                "updated_at": row.try_get::<chrono::DateTime<chrono::Utc>, _>("updated_at").map(|value| value.to_rfc3339()).unwrap_or_default()
            })
        })
        .collect::<Vec<_>>();

    Ok(serde_json::json!({ "rules": rules, "total": rules.len() }))
}

async fn tool_evaluate_rules(
    state: &Arc<AppState>,
    context: &RequestContext,
    arguments: serde_json::Value,
) -> Result<serde_json::Value, UaipError> {
    context.require_scope("automation", "write")?;

    let telemetry = arguments
        .get("telemetry")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    let device_states = arguments
        .get("device_states")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));

    let request = EvaluateRulesRequest {
        telemetry: serde_json::from_value(telemetry).map_err(|e| {
            UaipError::InvalidParameter(format!("invalid telemetry payload: {}", e))
        })?,
        device_states: serde_json::from_value(device_states).map_err(|e| {
            UaipError::InvalidParameter(format!("invalid device_states payload: {}", e))
        })?,
        execute_actions: arguments
            .get("execute_actions")
            .and_then(|value| value.as_bool()),
    };

    let response = evaluate_rules_internal(state, context.tenant_id, request).await?;
    serde_json::to_value(response).map_err(|e| {
        UaipError::InvalidMessage(format!("failed to serialize rule evaluation: {}", e))
    })
}

async fn tool_start_workflow(
    state: &Arc<AppState>,
    context: &RequestContext,
    arguments: serde_json::Value,
) -> Result<serde_json::Value, UaipError> {
    context.require_scope("automation", "write")?;
    let workflow_id = arguments
        .get("workflow_id")
        .and_then(|value| value.as_str())
        .ok_or_else(|| {
            UaipError::InvalidParameter("start_workflow requires workflow_id".to_string())
        })?;
    let input = arguments
        .get("input")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    let response = start_workflow_execution_internal(
        state,
        context.tenant_id,
        workflow_id,
        serde_json::from_value(input)
            .map_err(|e| UaipError::InvalidParameter(format!("invalid workflow input: {}", e)))?,
        arguments
            .get("auto_run")
            .and_then(|value| value.as_bool())
            .unwrap_or(true),
        arguments
            .get("max_steps")
            .and_then(|value| value.as_u64())
            .unwrap_or(100) as u32,
    )
    .await?;

    serde_json::to_value(response).map_err(|e| {
        UaipError::InvalidMessage(format!("failed to serialize workflow response: {}", e))
    })
}

impl ProviderConfigRecord {
    pub fn provider_kind_enum(&self) -> Result<ProviderKind, UaipError> {
        ProviderKind::from_db_value(&self.provider_kind).ok_or_else(|| {
            UaipError::InvalidConfiguration(format!(
                "unsupported provider kind '{}'",
                self.provider_kind
            ))
        })
    }
}

fn truncate(value: &str, max_len: usize) -> String {
    if value.len() <= max_len {
        return value.to_string();
    }
    let mut result = value[..max_len].to_string();
    result.push_str("...");
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_internal_tools_have_expected_entries() {
        let tools = internal_tools();
        assert!(tools.iter().any(|tool| tool.name == "list_devices"));
        assert!(tools.iter().any(|tool| tool.name == "start_workflow"));
    }

    #[test]
    fn test_parse_assistant_output_plain_text() {
        let parsed = parse_assistant_output("hello");
        assert_eq!(parsed.reply.as_deref(), Some("hello"));
        assert!(parsed.tool_calls.is_empty());
    }

    #[test]
    fn test_parse_assistant_output_json() {
        let parsed = parse_assistant_output(
            r#"{"reply":"ok","tool_calls":[{"name":"list_devices","arguments":{"limit":1}}]}"#,
        );
        assert_eq!(parsed.reply.as_deref(), Some("ok"));
        assert_eq!(parsed.tool_calls.len(), 1);
    }
}
