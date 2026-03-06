//! Scenario management and execution handlers.

use axum::{
    extract::{Path, State},
    Extension, Json,
};
use chrono::{Duration, Utc};
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use tracing::{error, warn};
use uaip_adapters::http::{HttpAdapter, HttpConfig};
use uaip_core::error::UaipError;
use uaip_orchestrator::scenario::{
    ActionExecution, Scenario, ScenarioAction, ScenarioActionConfig, ScenarioEngine,
    ScenarioExecution, ScenarioState, ScenarioTrigger, TriggerCondition, TriggerType,
};
use uuid::Uuid;

use crate::handlers::automation::{
    evaluate_rules_internal, start_workflow_execution_internal, EvaluateRulesRequest,
};
use crate::{
    api::rest::{ApiResult, AppState},
    request_context::RequestContext,
};

lazy_static! {
    static ref SCENARIO_ENGINE: Arc<RwLock<ScenarioEngine>> =
        Arc::new(RwLock::new(ScenarioEngine::new()));
}

#[derive(Debug, Deserialize)]
pub struct ScenarioActionInput {
    pub action: String,
    #[serde(default)]
    pub parameters: serde_json::Value,
    #[serde(default)]
    pub wait: Option<bool>,
    pub timeout_seconds: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct ScenarioTriggerInput {
    pub trigger_type: TriggerType,
    #[serde(default)]
    pub config: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub conditions: Vec<TriggerCondition>,
}

#[derive(Debug, Deserialize)]
pub struct CreateScenarioRequest {
    pub scenario_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub enabled: Option<bool>,
    pub triggers: Option<Vec<ScenarioTriggerInput>>,
    pub actions: Option<Vec<ScenarioActionInput>>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateScenarioRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub enabled: Option<bool>,
    pub triggers: Option<Vec<ScenarioTriggerInput>>,
    pub actions: Option<Vec<ScenarioActionInput>>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Serialize)]
pub struct ScenarioListResponse {
    pub scenarios: Vec<Scenario>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct ExecuteScenarioRequest {
    pub scenario_id: Option<String>,
    pub scenario_name: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub context: HashMap<String, serde_json::Value>,
    pub actions: Option<Vec<ScenarioActionInput>>,
    pub auto_create: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ExecuteScenarioResponse {
    pub scenario_id: String,
    pub execution_id: String,
    pub state: String,
    pub actions_executed: usize,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub result: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ScenarioExecutionListResponse {
    pub executions: Vec<ScenarioExecution>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct CleanupScenarioExecutionsRequest {
    pub older_than_seconds: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CleanupScenarioExecutionsResponse {
    pub remaining_executions: usize,
    pub cleaned_at: String,
}

fn require_automation_read(context: &RequestContext) -> Result<(), UaipError> {
    context.require_scope("automation", "read")
}

fn require_automation_write(context: &RequestContext) -> Result<(), UaipError> {
    context.require_scope("automation", "write")
}

pub async fn create_scenario(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CreateScenarioRequest>,
) -> ApiResult<Json<Scenario>> {
    require_automation_write(&context)?;

    if request.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter("name cannot be empty".to_string()).into());
    }

    let scenario_id = request
        .scenario_id
        .unwrap_or_else(|| format!("scenario_{}", Uuid::new_v4().simple()));
    let enabled = request.enabled.unwrap_or(true);
    let now = Utc::now();

    let scenario = Scenario {
        id: scenario_id.clone(),
        name: request.name,
        description: request.description,
        enabled,
        triggers: parse_triggers(request.triggers),
        actions: parse_actions(request.actions)?,
        state: if enabled {
            ScenarioState::Active
        } else {
            ScenarioState::Inactive
        },
        metadata: request.metadata,
        execution_count: 0,
        last_triggered: None,
        last_result: None,
        created_at: now,
        updated_at: now,
    };

    if let Some(pool) = state.db_pool.as_ref() {
        insert_scenario_db(pool, context.tenant_id, &scenario).await?;
    }

    let mut engine = SCENARIO_ENGINE.write().await;
    if engine.get_scenario(&scenario_id).is_none() {
        engine.register_scenario(scenario.clone())?;
    } else if let Some(slot) = engine.get_scenario_mut(&scenario_id) {
        *slot = scenario.clone();
    }

    Ok(Json(scenario))
}

pub async fn list_scenarios(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<ScenarioListResponse>> {
    require_automation_read(&context)?;

    let mut scenarios = if let Some(pool) = state.db_pool.as_ref() {
        list_scenarios_db(pool, context.tenant_id).await?
    } else {
        let engine = SCENARIO_ENGINE.read().await;
        engine.get_all_scenarios().into_iter().cloned().collect()
    };
    scenarios.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

    Ok(Json(ScenarioListResponse {
        total: scenarios.len(),
        scenarios,
    }))
}

pub async fn get_scenario(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(scenario_id): Path<String>,
) -> ApiResult<Json<Scenario>> {
    require_automation_read(&context)?;

    let scenario = if let Some(pool) = state.db_pool.as_ref() {
        get_scenario_db(pool, context.tenant_id, &scenario_id).await?
    } else {
        let engine = SCENARIO_ENGINE.read().await;
        engine
            .get_scenario(&scenario_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Scenario '{}' not found", scenario_id)))?
    };

    Ok(Json(scenario))
}

pub async fn update_scenario(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(scenario_id): Path<String>,
    Json(request): Json<UpdateScenarioRequest>,
) -> ApiResult<Json<Scenario>> {
    require_automation_write(&context)?;

    if let Some(name) = request.name.as_ref() {
        if name.trim().is_empty() {
            return Err(UaipError::InvalidParameter("name cannot be empty".to_string()).into());
        }
    }

    let current = if let Some(pool) = state.db_pool.as_ref() {
        get_scenario_db(pool, context.tenant_id, &scenario_id).await?
    } else {
        let engine = SCENARIO_ENGINE.read().await;
        engine
            .get_scenario(&scenario_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Scenario '{}' not found", scenario_id)))?
    };

    let triggers = match request.triggers {
        Some(values) if values.is_empty() => {
            return Err(UaipError::InvalidParameter(
                "triggers cannot be empty when provided".to_string(),
            )
            .into())
        }
        Some(values) => parse_triggers(Some(values)),
        None => current.triggers.clone(),
    };

    let actions = match request.actions {
        Some(values) if values.is_empty() => {
            return Err(UaipError::InvalidParameter(
                "actions cannot be empty when provided".to_string(),
            )
            .into())
        }
        Some(values) => parse_actions(Some(values))?,
        None => current.actions.clone(),
    };

    let enabled = request.enabled.unwrap_or(current.enabled);
    let updated = Scenario {
        id: scenario_id.clone(),
        name: request.name.unwrap_or(current.name),
        description: request.description.or(current.description),
        enabled,
        triggers,
        actions,
        state: if enabled {
            ScenarioState::Active
        } else {
            ScenarioState::Inactive
        },
        metadata: request.metadata.unwrap_or(current.metadata),
        execution_count: current.execution_count,
        last_triggered: current.last_triggered,
        last_result: current.last_result,
        created_at: current.created_at,
        updated_at: Utc::now(),
    };

    if let Some(pool) = state.db_pool.as_ref() {
        update_scenario_db(pool, context.tenant_id, &updated).await?;
    }

    let mut engine = SCENARIO_ENGINE.write().await;
    if let Some(slot) = engine.get_scenario_mut(&scenario_id) {
        *slot = updated.clone();
    } else {
        engine.register_scenario(updated.clone())?;
    }

    Ok(Json(updated))
}

pub async fn delete_scenario(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(scenario_id): Path<String>,
) -> ApiResult<Json<bool>> {
    require_automation_write(&context)?;

    if let Some(pool) = state.db_pool.as_ref() {
        delete_scenario_db(pool, context.tenant_id, &scenario_id).await?;
    }

    let mut engine = SCENARIO_ENGINE.write().await;
    if engine.get_scenario(&scenario_id).is_some() {
        engine.unregister_scenario(&scenario_id)?;
    }

    Ok(Json(true))
}

pub async fn enable_scenario(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(scenario_id): Path<String>,
) -> ApiResult<Json<Scenario>> {
    require_automation_write(&context)?;
    let scenario = set_scenario_enabled(&state, context.tenant_id, &scenario_id, true).await?;
    Ok(Json(scenario))
}

pub async fn disable_scenario(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(scenario_id): Path<String>,
) -> ApiResult<Json<Scenario>> {
    require_automation_write(&context)?;
    let scenario = set_scenario_enabled(&state, context.tenant_id, &scenario_id, false).await?;
    Ok(Json(scenario))
}

pub async fn list_scenario_executions(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(scenario_id): Path<String>,
) -> ApiResult<Json<ScenarioExecutionListResponse>> {
    require_automation_read(&context)?;

    let mut executions = if let Some(pool) = state.db_pool.as_ref() {
        list_scenario_executions_db(pool, context.tenant_id, &scenario_id).await?
    } else {
        let engine = SCENARIO_ENGINE.read().await;
        engine
            .get_scenario_executions(&scenario_id)
            .into_iter()
            .cloned()
            .collect::<Vec<_>>()
    };
    executions.sort_by(|a, b| b.started_at.cmp(&a.started_at));

    Ok(Json(ScenarioExecutionListResponse {
        total: executions.len(),
        executions,
    }))
}

pub async fn get_scenario_execution(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(execution_id): Path<String>,
) -> ApiResult<Json<ScenarioExecution>> {
    require_automation_read(&context)?;

    let execution = if let Some(pool) = state.db_pool.as_ref() {
        get_scenario_execution_db(pool, context.tenant_id, &execution_id).await?
    } else {
        let engine = SCENARIO_ENGINE.read().await;
        engine
            .get_execution(&execution_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Execution '{}' not found", execution_id)))?
    };

    Ok(Json(execution))
}

pub async fn cleanup_scenario_executions(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CleanupScenarioExecutionsRequest>,
) -> ApiResult<Json<CleanupScenarioExecutionsResponse>> {
    require_automation_write(&context)?;

    let older_than_seconds = request.older_than_seconds.unwrap_or(3600);

    {
        let mut engine = SCENARIO_ENGINE.write().await;
        engine.cleanup_executions(older_than_seconds);
    }

    let remaining_executions = if let Some(pool) = state.db_pool.as_ref() {
        let cutoff = Utc::now() - Duration::seconds(older_than_seconds);
        sqlx::query(
            "DELETE FROM scenario_executions
             WHERE tenant_id = $1
               AND completed_at IS NOT NULL
               AND completed_at < $2",
        )
        .bind(context.tenant_id)
        .bind(cutoff)
        .execute(pool)
        .await
        .map_err(|e| {
            error!("Failed to cleanup scenario executions in DB: {}", e);
            UaipError::DatabaseError("Failed to cleanup scenario executions".to_string())
        })?;

        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*)
             FROM scenario_executions
             WHERE tenant_id = $1",
        )
        .bind(context.tenant_id)
        .fetch_one(pool)
        .await
        .map_err(|e| {
            error!("Failed to count scenario executions in DB: {}", e);
            UaipError::DatabaseError("Failed to count scenario executions".to_string())
        })? as usize
    } else {
        count_in_memory_scenario_executions().await
    };

    Ok(Json(CleanupScenarioExecutionsResponse {
        remaining_executions,
        cleaned_at: Utc::now().to_rfc3339(),
    }))
}

pub async fn execute_scenario(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<ExecuteScenarioRequest>,
) -> ApiResult<Json<ExecuteScenarioResponse>> {
    require_automation_write(&context)?;

    let scenario_id = request
        .scenario_id
        .unwrap_or_else(|| format!("scenario_{}", Uuid::new_v4().simple()));
    let auto_create = request.auto_create.unwrap_or(true);

    let scenario_from_db = if let Some(pool) = state.db_pool.as_ref() {
        get_scenario_db_optional(pool, context.tenant_id, &scenario_id).await?
    } else {
        None
    };

    let (execution_id, actions_to_run, started_at) = {
        let mut engine = SCENARIO_ENGINE.write().await;

        if let Some(db_scenario) = scenario_from_db.clone() {
            if engine.get_scenario(&scenario_id).is_none() {
                engine.register_scenario(db_scenario)?;
            } else if let Some(slot) = engine.get_scenario_mut(&scenario_id) {
                *slot = db_scenario;
            }
        }

        if engine.get_scenario(&scenario_id).is_none() {
            if !auto_create {
                return Err(
                    UaipError::NotFound(format!("Scenario '{}' not found", scenario_id)).into(),
                );
            }

            let scenario = build_manual_scenario(
                scenario_id.clone(),
                request
                    .scenario_name
                    .unwrap_or_else(|| format!("Manual {}", &scenario_id)),
                request.description,
                request.actions,
            )?;

            if let Some(pool) = state.db_pool.as_ref() {
                insert_scenario_db(pool, context.tenant_id, &scenario).await?;
            }

            engine.register_scenario(scenario)?;
        }

        let execution_id = engine.trigger_scenario(&scenario_id, request.context.clone())?;
        let scenario = engine
            .get_scenario(&scenario_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Scenario '{}' not found", scenario_id)))?;
        let execution = engine
            .get_execution(&execution_id)
            .cloned()
            .ok_or_else(|| UaipError::InternalError("Execution disappeared".to_string()))?;

        (execution_id, scenario.actions, execution.started_at)
    };

    if let Some(pool) = state.db_pool.as_ref() {
        sqlx::query(
            "UPDATE scenarios
             SET execution_count = execution_count + 1,
                 last_triggered = NOW(),
                 state = 'executing',
                 updated_at = NOW()
             WHERE id = $1 AND tenant_id = $2",
        )
        .bind(&scenario_id)
        .bind(context.tenant_id)
        .execute(pool)
        .await
        .map_err(|e| {
            error!(
                "Failed to update scenario execution metadata for {}: {}",
                scenario_id, e
            );
            UaipError::DatabaseError("Failed to update scenario execution metadata".to_string())
        })?;
    }

    let mut executed_actions = Vec::new();
    let mut failure: Option<String> = None;

    for action_config in actions_to_run {
        let action_started = Utc::now();
        match execute_scenario_action(
            &state,
            context.tenant_id,
            &scenario_id,
            &request.context,
            &action_config,
        )
        .await
        {
            Ok(result) => {
                executed_actions.push(ActionExecution {
                    action: action_config.action,
                    parameters: action_config.parameters,
                    result,
                    error: None,
                    started_at: action_started,
                    completed_at: Some(Utc::now()),
                });
            }
            Err(e) => {
                let message = e.to_string();
                executed_actions.push(ActionExecution {
                    action: action_config.action,
                    parameters: action_config.parameters,
                    result: None,
                    error: Some(message.clone()),
                    started_at: action_started,
                    completed_at: Some(Utc::now()),
                });
                failure = Some(message);
                break;
            }
        }
    }

    let (final_state, completed_at, result_text) = {
        let mut engine = SCENARIO_ENGINE.write().await;

        let execution = engine.get_execution_mut(&execution_id).ok_or_else(|| {
            UaipError::NotFound(format!("Execution '{}' not found", execution_id))
        })?;
        execution.actions_executed = executed_actions.clone();
        execution.completed_at = Some(Utc::now());

        if let Some(error_text) = failure.clone() {
            execution.state = ScenarioState::Failed;
            execution.error = Some(error_text);
        } else {
            execution.state = ScenarioState::Completed;
            execution.error = None;
        }

        let final_state = execution.state.clone();
        let completed_at = execution.completed_at;
        let result_text = if final_state == ScenarioState::Failed {
            "failed".to_string()
        } else {
            "success".to_string()
        };

        if let Some(scenario) = engine.get_scenario_mut(&scenario_id) {
            scenario.state = ScenarioState::Active;
            scenario.last_result = Some(result_text.clone());
            scenario.updated_at = Utc::now();
        }

        (final_state, completed_at, result_text)
    };

    let persisted_execution = ScenarioExecution {
        id: execution_id.clone(),
        scenario_id: scenario_id.clone(),
        trigger: TriggerType::Manual,
        state: final_state.clone(),
        trigger_context: request.context,
        actions_executed: executed_actions,
        error: if final_state == ScenarioState::Failed {
            failure.clone()
        } else {
            None
        },
        started_at,
        completed_at,
    };

    if let Some(pool) = state.db_pool.as_ref() {
        persist_scenario_execution_db(pool, context.tenant_id, &persisted_execution).await?;

        sqlx::query(
            "UPDATE scenarios
             SET state = 'active', last_result = $1, updated_at = NOW()
             WHERE id = $2 AND tenant_id = $3",
        )
        .bind(&result_text)
        .bind(&scenario_id)
        .bind(context.tenant_id)
        .execute(pool)
        .await
        .map_err(|e| {
            error!("Failed to finalize scenario {}: {}", scenario_id, e);
            UaipError::DatabaseError("Failed to finalize scenario execution".to_string())
        })?;
    }

    Ok(Json(ExecuteScenarioResponse {
        scenario_id,
        execution_id,
        state: scenario_state_to_db(&final_state).to_string(),
        actions_executed: persisted_execution.actions_executed.len(),
        started_at: persisted_execution.started_at.to_rfc3339(),
        completed_at: persisted_execution.completed_at.map(|dt| dt.to_rfc3339()),
        result: Some(result_text),
    }))
}

async fn set_scenario_enabled(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    scenario_id: &str,
    enabled: bool,
) -> Result<Scenario, UaipError> {
    let scenario = if let Some(pool) = state.db_pool.as_ref() {
        let state_value = if enabled { "active" } else { "inactive" };
        let result = sqlx::query(
            "UPDATE scenarios
             SET enabled = $1, state = $2, updated_at = NOW()
             WHERE id = $3 AND tenant_id = $4",
        )
        .bind(enabled)
        .bind(state_value)
        .bind(scenario_id)
        .bind(tenant_id)
        .execute(pool)
        .await
        .map_err(|e| {
            error!("Failed to update scenario {} state: {}", scenario_id, e);
            UaipError::DatabaseError("Failed to update scenario state".to_string())
        })?;

        if result.rows_affected() == 0 {
            return Err(UaipError::NotFound(format!(
                "Scenario '{}' not found",
                scenario_id
            )));
        }

        get_scenario_db(pool, tenant_id, scenario_id).await?
    } else {
        let mut engine = SCENARIO_ENGINE.write().await;
        if enabled {
            engine.enable_scenario(scenario_id)?;
        } else {
            engine.disable_scenario(scenario_id)?;
        }
        engine
            .get_scenario(scenario_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Scenario '{}' not found", scenario_id)))?
    };

    let mut engine = SCENARIO_ENGINE.write().await;
    if let Some(slot) = engine.get_scenario_mut(scenario_id) {
        *slot = scenario.clone();
    } else {
        engine.register_scenario(scenario.clone())?;
    }

    Ok(scenario)
}

async fn count_in_memory_scenario_executions() -> usize {
    let engine = SCENARIO_ENGINE.read().await;
    engine
        .get_all_scenarios()
        .into_iter()
        .map(|scenario| engine.get_scenario_executions(&scenario.id).len())
        .sum()
}

async fn execute_scenario_action(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    scenario_id: &str,
    context: &HashMap<String, serde_json::Value>,
    action_config: &ScenarioActionConfig,
) -> Result<Option<serde_json::Value>, UaipError> {
    match action_config.action {
        ScenarioAction::ExecuteWorkflow => {
            let workflow_id = action_config
                .parameters
                .get("workflow_id")
                .and_then(|value| value.as_str())
                .ok_or_else(|| {
                    UaipError::InvalidParameter("execute_workflow requires workflow_id".to_string())
                })?;

            let input = match action_config.parameters.get("input") {
                Some(serde_json::Value::Object(obj)) => obj
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect::<HashMap<_, _>>(),
                _ => HashMap::new(),
            };

            let max_steps = action_config
                .parameters
                .get("max_steps")
                .and_then(|value| value.as_u64())
                .unwrap_or(100) as u32;
            let auto_run = action_config
                .parameters
                .get("auto_run")
                .and_then(|value| value.as_bool())
                .unwrap_or(true);

            let execution = start_workflow_execution_internal(
                state,
                tenant_id,
                workflow_id,
                input,
                auto_run,
                max_steps,
            )
            .await?;
            Ok(Some(serde_json::to_value(execution).map_err(|e| {
                UaipError::InvalidMessage(format!("Failed to serialize workflow execution: {}", e))
            })?))
        }
        ScenarioAction::EvaluateRule => {
            let mut telemetry = HashMap::new();
            for (key, value) in context {
                telemetry.insert(key.clone(), value.clone());
            }
            if let Some(serde_json::Value::Object(obj)) = action_config.parameters.get("telemetry")
            {
                for (key, value) in obj {
                    telemetry.insert(key.clone(), value.clone());
                }
            }

            let device_states = parse_device_states(action_config.parameters.get("device_states"));
            let execute_actions = action_config
                .parameters
                .get("execute_actions")
                .and_then(|value| value.as_bool())
                .unwrap_or(true);

            let response = evaluate_rules_internal(
                state,
                tenant_id,
                EvaluateRulesRequest {
                    telemetry,
                    device_states,
                    execute_actions: Some(execute_actions),
                },
            )
            .await?;

            Ok(Some(serde_json::to_value(response).map_err(|e| {
                UaipError::InvalidMessage(format!("Failed to serialize rule evaluation: {}", e))
            })?))
        }
        ScenarioAction::SendNotification => {
            write_scenario_audit(
                state,
                tenant_id,
                scenario_id,
                "send_notification",
                true,
                None,
                map_from_json_object(&action_config.parameters),
            )
            .await?;
            Ok(Some(serde_json::json!({"status": "sent"})))
        }
        ScenarioAction::CustomAction => {
            if let Some(url) = action_config
                .parameters
                .get("url")
                .or_else(|| action_config.parameters.get("webhook_url"))
                .and_then(|value| value.as_str())
            {
                let payload = action_config
                    .parameters
                    .get("payload")
                    .cloned()
                    .unwrap_or_else(|| {
                        serde_json::Value::Object(
                            action_config
                                .parameters
                                .iter()
                                .map(|(k, v)| (k.clone(), v.clone()))
                                .collect(),
                        )
                    });

                let adapter = HttpAdapter::new(HttpConfig {
                    base_url: url.to_string(),
                    timeout_seconds: 10,
                    max_retries: 2,
                    retry_delay_ms: 500,
                    default_headers: HashMap::new(),
                    auth: None,
                    verify_tls: true,
                    pool_max_idle_per_host: 4,
                })?;

                let response = adapter.post_json("", &payload).await?;
                if !response.status().is_success() {
                    return Err(UaipError::ConnectionError(format!(
                        "Webhook call failed with status {}",
                        response.status()
                    )));
                }

                Ok(Some(
                    serde_json::json!({"status": "webhook_sent", "url": url}),
                ))
            } else {
                write_scenario_audit(
                    state,
                    tenant_id,
                    scenario_id,
                    "custom_action",
                    true,
                    None,
                    map_from_json_object(&action_config.parameters),
                )
                .await?;
                Ok(Some(serde_json::json!({"status": "executed"})))
            }
        }
    }
}

async fn insert_scenario_db(
    pool: &PgPool,
    tenant_id: Uuid,
    scenario: &Scenario,
) -> Result<(), UaipError> {
    sqlx::query(
        "INSERT INTO scenarios (
            id, tenant_id, name, description, enabled, triggers, actions, state,
            metadata, execution_count, last_triggered, last_result, created_at, updated_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
    )
    .bind(&scenario.id)
    .bind(tenant_id)
    .bind(&scenario.name)
    .bind(&scenario.description)
    .bind(scenario.enabled)
    .bind(serde_json::to_value(&scenario.triggers).map_err(|e| {
        UaipError::InvalidMessage(format!("Failed to serialize scenario triggers: {}", e))
    })?)
    .bind(serde_json::to_value(&scenario.actions).map_err(|e| {
        UaipError::InvalidMessage(format!("Failed to serialize scenario actions: {}", e))
    })?)
    .bind(scenario_state_to_db(&scenario.state))
    .bind(serde_json::to_value(&scenario.metadata).map_err(|e| {
        UaipError::InvalidMessage(format!("Failed to serialize scenario metadata: {}", e))
    })?)
    .bind(i64::try_from(scenario.execution_count).unwrap_or(i64::MAX))
    .bind(scenario.last_triggered)
    .bind(&scenario.last_result)
    .bind(scenario.created_at)
    .bind(scenario.updated_at)
    .execute(pool)
    .await
    .map_err(|e| {
        error!("Failed to insert scenario {}: {}", scenario.id, e);
        UaipError::DatabaseError("Failed to insert scenario".to_string())
    })?;

    Ok(())
}

async fn update_scenario_db(
    pool: &PgPool,
    tenant_id: Uuid,
    scenario: &Scenario,
) -> Result<(), UaipError> {
    let result = sqlx::query(
        "UPDATE scenarios
         SET name = $1,
             description = $2,
             enabled = $3,
             triggers = $4,
             actions = $5,
             state = $6,
             metadata = $7,
             execution_count = $8,
             last_triggered = $9,
             last_result = $10,
             updated_at = $11
         WHERE id = $12 AND tenant_id = $13",
    )
    .bind(&scenario.name)
    .bind(&scenario.description)
    .bind(scenario.enabled)
    .bind(serde_json::to_value(&scenario.triggers).map_err(|e| {
        UaipError::InvalidMessage(format!("Failed to serialize scenario triggers: {}", e))
    })?)
    .bind(serde_json::to_value(&scenario.actions).map_err(|e| {
        UaipError::InvalidMessage(format!("Failed to serialize scenario actions: {}", e))
    })?)
    .bind(scenario_state_to_db(&scenario.state))
    .bind(serde_json::to_value(&scenario.metadata).map_err(|e| {
        UaipError::InvalidMessage(format!("Failed to serialize scenario metadata: {}", e))
    })?)
    .bind(i64::try_from(scenario.execution_count).unwrap_or(i64::MAX))
    .bind(scenario.last_triggered)
    .bind(&scenario.last_result)
    .bind(scenario.updated_at)
    .bind(&scenario.id)
    .bind(tenant_id)
    .execute(pool)
    .await
    .map_err(|e| {
        error!("Failed to update scenario {}: {}", scenario.id, e);
        UaipError::DatabaseError("Failed to update scenario".to_string())
    })?;

    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!(
            "Scenario '{}' not found",
            scenario.id
        )));
    }

    Ok(())
}

async fn list_scenarios_db(pool: &PgPool, tenant_id: Uuid) -> Result<Vec<Scenario>, UaipError> {
    let rows = sqlx::query(
        "SELECT id, name, description, enabled, triggers, actions, state, metadata,
                execution_count, last_triggered, last_result, created_at, updated_at
         FROM scenarios
         WHERE tenant_id = $1
         ORDER BY updated_at DESC",
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        error!("Failed to list scenarios: {}", e);
        UaipError::DatabaseError("Failed to list scenarios".to_string())
    })?;

    rows.into_iter().map(row_to_scenario).collect()
}

async fn get_scenario_db(
    pool: &PgPool,
    tenant_id: Uuid,
    scenario_id: &str,
) -> Result<Scenario, UaipError> {
    get_scenario_db_optional(pool, tenant_id, scenario_id)
        .await?
        .ok_or_else(|| UaipError::NotFound(format!("Scenario '{}' not found", scenario_id)))
}

async fn get_scenario_db_optional(
    pool: &PgPool,
    tenant_id: Uuid,
    scenario_id: &str,
) -> Result<Option<Scenario>, UaipError> {
    let row = sqlx::query(
        "SELECT id, name, description, enabled, triggers, actions, state, metadata,
                execution_count, last_triggered, last_result, created_at, updated_at
         FROM scenarios
         WHERE id = $1 AND tenant_id = $2",
    )
    .bind(scenario_id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| {
        error!("Failed to fetch scenario {}: {}", scenario_id, e);
        UaipError::DatabaseError("Failed to fetch scenario".to_string())
    })?;

    match row {
        Some(row) => Ok(Some(row_to_scenario(row)?)),
        None => Ok(None),
    }
}

async fn delete_scenario_db(
    pool: &PgPool,
    tenant_id: Uuid,
    scenario_id: &str,
) -> Result<(), UaipError> {
    let result = sqlx::query("DELETE FROM scenarios WHERE id = $1 AND tenant_id = $2")
        .bind(scenario_id)
        .bind(tenant_id)
        .execute(pool)
        .await
        .map_err(|e| {
            error!("Failed to delete scenario {}: {}", scenario_id, e);
            UaipError::DatabaseError("Failed to delete scenario".to_string())
        })?;

    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!(
            "Scenario '{}' not found",
            scenario_id
        )));
    }

    Ok(())
}

async fn persist_scenario_execution_db(
    pool: &PgPool,
    tenant_id: Uuid,
    execution: &ScenarioExecution,
) -> Result<(), UaipError> {
    sqlx::query(
        "INSERT INTO scenario_executions (
            id, tenant_id, scenario_id, trigger, state, trigger_context,
            actions_executed, error, started_at, completed_at, updated_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, NOW())
         ON CONFLICT (id) DO UPDATE SET
            tenant_id = EXCLUDED.tenant_id,
            scenario_id = EXCLUDED.scenario_id,
            trigger = EXCLUDED.trigger,
            state = EXCLUDED.state,
            trigger_context = EXCLUDED.trigger_context,
            actions_executed = EXCLUDED.actions_executed,
            error = EXCLUDED.error,
            completed_at = EXCLUDED.completed_at,
            updated_at = NOW()",
    )
    .bind(&execution.id)
    .bind(tenant_id)
    .bind(&execution.scenario_id)
    .bind(trigger_type_to_db(&execution.trigger))
    .bind(scenario_state_to_db(&execution.state))
    .bind(
        serde_json::to_value(&execution.trigger_context).map_err(|e| {
            UaipError::InvalidMessage(format!("Failed to serialize trigger context: {}", e))
        })?,
    )
    .bind(
        serde_json::to_value(&execution.actions_executed).map_err(|e| {
            UaipError::InvalidMessage(format!("Failed to serialize action executions: {}", e))
        })?,
    )
    .bind(&execution.error)
    .bind(execution.started_at)
    .bind(execution.completed_at)
    .execute(pool)
    .await
    .map_err(|e| {
        error!(
            "Failed to persist scenario execution {}: {}",
            execution.id, e
        );
        UaipError::DatabaseError("Failed to persist scenario execution".to_string())
    })?;

    Ok(())
}

async fn list_scenario_executions_db(
    pool: &PgPool,
    tenant_id: Uuid,
    scenario_id: &str,
) -> Result<Vec<ScenarioExecution>, UaipError> {
    let rows = sqlx::query(
        "SELECT id, scenario_id, trigger, state, trigger_context,
                actions_executed, error, started_at, completed_at
         FROM scenario_executions
         WHERE scenario_id = $1 AND tenant_id = $2
         ORDER BY started_at DESC",
    )
    .bind(scenario_id)
    .bind(tenant_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        error!(
            "Failed to list scenario executions for {}: {}",
            scenario_id, e
        );
        UaipError::DatabaseError("Failed to list scenario executions".to_string())
    })?;

    rows.into_iter().map(row_to_scenario_execution).collect()
}

async fn get_scenario_execution_db(
    pool: &PgPool,
    tenant_id: Uuid,
    execution_id: &str,
) -> Result<ScenarioExecution, UaipError> {
    let row = sqlx::query(
        "SELECT id, scenario_id, trigger, state, trigger_context,
                actions_executed, error, started_at, completed_at
         FROM scenario_executions
         WHERE id = $1 AND tenant_id = $2",
    )
    .bind(execution_id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| {
        error!("Failed to fetch scenario execution {}: {}", execution_id, e);
        UaipError::DatabaseError("Failed to fetch scenario execution".to_string())
    })?
    .ok_or_else(|| UaipError::NotFound(format!("Execution '{}' not found", execution_id)))?;

    row_to_scenario_execution(row)
}

async fn write_scenario_audit(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    scenario_id: &str,
    action: &str,
    success: bool,
    error_message: Option<String>,
    metadata: HashMap<String, serde_json::Value>,
) -> Result<(), UaipError> {
    if let Some(pool) = state.db_pool.as_ref() {
        sqlx::query(
            "INSERT INTO audit_log (
                id, tenant_id, timestamp, entity_id, entity_type, action, success, error_message, metadata
             ) VALUES ($1, $2, NOW(), $3, $4, $5, $6, $7, $8)",
        )
        .bind(Uuid::new_v4())
        .bind(tenant_id)
        .bind(None::<Uuid>)
        .bind("scenario")
        .bind(format!("scenario:{}:{}", scenario_id, action))
        .bind(success)
        .bind(error_message)
        .bind(serde_json::to_value(metadata).map_err(|e| {
            UaipError::InvalidMessage(format!(
                "Failed to serialize scenario audit metadata: {}",
                e
            ))
        })?)
        .execute(pool)
        .await
        .map_err(|e| {
            error!(
                "Failed to write scenario audit log for {}: {}",
                scenario_id, e
            );
            UaipError::DatabaseError("Failed to write scenario audit log".to_string())
        })?;
    } else {
        warn!(
            "Scenario audit skipped (db not configured): {}",
            scenario_id
        );
    }

    Ok(())
}

fn row_to_scenario(row: sqlx::postgres::PgRow) -> Result<Scenario, UaipError> {
    let triggers: serde_json::Value = row
        .try_get("triggers")
        .unwrap_or_else(|_| serde_json::json!([]));
    let actions: serde_json::Value = row
        .try_get("actions")
        .unwrap_or_else(|_| serde_json::json!([]));
    let metadata_value: serde_json::Value = row
        .try_get("metadata")
        .unwrap_or_else(|_| serde_json::json!({}));

    Ok(Scenario {
        id: row
            .try_get("id")
            .map_err(|_| UaipError::InternalError("Invalid scenario row".to_string()))?,
        name: row
            .try_get("name")
            .map_err(|_| UaipError::InternalError("Invalid scenario row".to_string()))?,
        description: row.try_get("description").ok(),
        enabled: row.try_get("enabled").unwrap_or(true),
        triggers: serde_json::from_value(triggers).unwrap_or_default(),
        actions: serde_json::from_value(actions).unwrap_or_default(),
        state: scenario_state_from_db(
            &row.try_get::<String, _>("state")
                .unwrap_or_else(|_| "active".to_string()),
        ),
        metadata: map_from_json_object_value(metadata_value),
        execution_count: row.try_get::<i64, _>("execution_count").unwrap_or(0).max(0) as u64,
        last_triggered: row.try_get("last_triggered").ok(),
        last_result: row.try_get("last_result").ok(),
        created_at: row.try_get("created_at").unwrap_or_else(|_| Utc::now()),
        updated_at: row.try_get("updated_at").unwrap_or_else(|_| Utc::now()),
    })
}

fn row_to_scenario_execution(row: sqlx::postgres::PgRow) -> Result<ScenarioExecution, UaipError> {
    let trigger_context: serde_json::Value = row
        .try_get("trigger_context")
        .unwrap_or_else(|_| serde_json::json!({}));
    let actions_executed: serde_json::Value = row
        .try_get("actions_executed")
        .unwrap_or_else(|_| serde_json::json!([]));

    Ok(ScenarioExecution {
        id: row
            .try_get("id")
            .map_err(|_| UaipError::InternalError("Invalid scenario execution row".to_string()))?,
        scenario_id: row
            .try_get("scenario_id")
            .map_err(|_| UaipError::InternalError("Invalid scenario execution row".to_string()))?,
        trigger: trigger_type_from_db(
            &row.try_get::<String, _>("trigger")
                .unwrap_or_else(|_| "manual".to_string()),
        ),
        state: scenario_state_from_db(
            &row.try_get::<String, _>("state")
                .unwrap_or_else(|_| "executing".to_string()),
        ),
        trigger_context: map_from_json_object_value(trigger_context),
        actions_executed: serde_json::from_value(actions_executed).unwrap_or_default(),
        error: row.try_get("error").ok(),
        started_at: row.try_get("started_at").unwrap_or_else(|_| Utc::now()),
        completed_at: row.try_get("completed_at").ok(),
    })
}

fn scenario_state_to_db(state: &ScenarioState) -> &'static str {
    match state {
        ScenarioState::Active => "active",
        ScenarioState::Inactive => "inactive",
        ScenarioState::Executing => "executing",
        ScenarioState::Completed => "completed",
        ScenarioState::Failed => "failed",
    }
}

fn scenario_state_from_db(value: &str) -> ScenarioState {
    match value.to_lowercase().as_str() {
        "inactive" => ScenarioState::Inactive,
        "executing" => ScenarioState::Executing,
        "completed" => ScenarioState::Completed,
        "failed" => ScenarioState::Failed,
        _ => ScenarioState::Active,
    }
}

fn trigger_type_to_db(trigger: &TriggerType) -> &'static str {
    match trigger {
        TriggerType::DeviceEvent => "device_event",
        TriggerType::Schedule => "schedule",
        TriggerType::Manual => "manual",
        TriggerType::RuleTriggered => "rule_triggered",
        TriggerType::Webhook => "webhook",
        TriggerType::SystemEvent => "system_event",
    }
}

fn trigger_type_from_db(value: &str) -> TriggerType {
    match value.to_lowercase().as_str() {
        "device_event" => TriggerType::DeviceEvent,
        "schedule" => TriggerType::Schedule,
        "rule_triggered" => TriggerType::RuleTriggered,
        "webhook" => TriggerType::Webhook,
        "system_event" => TriggerType::SystemEvent,
        _ => TriggerType::Manual,
    }
}

fn map_from_json_object(
    map: &HashMap<String, serde_json::Value>,
) -> HashMap<String, serde_json::Value> {
    map.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

fn map_from_json_object_value(value: serde_json::Value) -> HashMap<String, serde_json::Value> {
    match value {
        serde_json::Value::Object(obj) => obj.into_iter().collect(),
        _ => HashMap::new(),
    }
}

fn parse_device_states(
    value: Option<&serde_json::Value>,
) -> HashMap<String, HashMap<String, serde_json::Value>> {
    let mut output = HashMap::new();
    if let Some(serde_json::Value::Object(devices)) = value {
        for (device_id, device_state) in devices {
            if let serde_json::Value::Object(state_obj) = device_state {
                output.insert(
                    device_id.clone(),
                    state_obj
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect(),
                );
            }
        }
    }
    output
}

fn build_manual_scenario(
    scenario_id: String,
    name: String,
    description: Option<String>,
    actions: Option<Vec<ScenarioActionInput>>,
) -> Result<Scenario, UaipError> {
    let now = Utc::now();
    Ok(Scenario {
        id: scenario_id,
        name,
        description,
        enabled: true,
        triggers: vec![ScenarioTrigger {
            trigger_type: TriggerType::Manual,
            config: HashMap::new(),
            conditions: vec![],
        }],
        actions: parse_actions(actions)?,
        state: ScenarioState::Active,
        metadata: HashMap::new(),
        execution_count: 0,
        last_triggered: None,
        last_result: None,
        created_at: now,
        updated_at: now,
    })
}

fn parse_triggers(triggers: Option<Vec<ScenarioTriggerInput>>) -> Vec<ScenarioTrigger> {
    match triggers {
        Some(values) if !values.is_empty() => values
            .into_iter()
            .map(|value| ScenarioTrigger {
                trigger_type: value.trigger_type,
                config: value.config,
                conditions: value.conditions,
            })
            .collect(),
        _ => vec![ScenarioTrigger {
            trigger_type: TriggerType::Manual,
            config: HashMap::new(),
            conditions: vec![],
        }],
    }
}

fn parse_actions(
    actions: Option<Vec<ScenarioActionInput>>,
) -> Result<Vec<ScenarioActionConfig>, UaipError> {
    match actions {
        Some(values) if !values.is_empty() => values
            .into_iter()
            .map(|value| {
                let action = parse_action_type(&value.action)?;
                let parameters = match value.parameters {
                    serde_json::Value::Object(obj) => obj.into_iter().collect(),
                    serde_json::Value::Null => HashMap::new(),
                    _ => {
                        return Err(UaipError::InvalidParameter(
                            "action.parameters must be a JSON object".to_string(),
                        ));
                    }
                };
                Ok(ScenarioActionConfig {
                    action,
                    parameters,
                    wait: value.wait.unwrap_or(true),
                    timeout_seconds: value.timeout_seconds,
                })
            })
            .collect(),
        _ => Ok(vec![default_action()]),
    }
}

fn parse_action_type(value: &str) -> Result<ScenarioAction, UaipError> {
    match value.trim().to_lowercase().as_str() {
        "execute_workflow" => Ok(ScenarioAction::ExecuteWorkflow),
        "evaluate_rule" => Ok(ScenarioAction::EvaluateRule),
        "send_notification" => Ok(ScenarioAction::SendNotification),
        "custom_action" => Ok(ScenarioAction::CustomAction),
        _ => Err(UaipError::InvalidParameter(format!(
            "Unsupported action '{}'",
            value
        ))),
    }
}

fn default_action() -> ScenarioActionConfig {
    let mut parameters = HashMap::new();
    parameters.insert(
        "message".to_string(),
        serde_json::Value::String("Manual scenario execution".to_string()),
    );

    ScenarioActionConfig {
        action: ScenarioAction::SendNotification,
        parameters,
        wait: true,
        timeout_seconds: Some(30),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_context(scopes: &[&str]) -> Extension<RequestContext> {
        Extension(RequestContext {
            subject_id: "test-user".to_string(),
            client_id: "test-client".to_string(),
            entity_type: "user".to_string(),
            tenant_id: Uuid::parse_str("00000000-0000-0000-0000-000000000001")
                .expect("valid tenant"),
            scopes: scopes.iter().map(|scope| (*scope).to_string()).collect(),
        })
    }

    #[test]
    fn test_parse_default_actions() {
        let actions = parse_actions(None).expect("parse default actions");
        assert_eq!(actions.len(), 1);
    }

    #[test]
    fn test_parse_invalid_action() {
        let actions = vec![ScenarioActionInput {
            action: "unknown_action".to_string(),
            parameters: serde_json::json!({}),
            wait: None,
            timeout_seconds: None,
        }];
        let result = parse_actions(Some(actions));
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_execute_scenario_auto_create() {
        let state = Arc::new(AppState::new());
        let context = test_context(&["automation:read", "automation:write"]);
        let request = ExecuteScenarioRequest {
            scenario_id: None,
            scenario_name: Some("Test scenario".to_string()),
            description: None,
            context: HashMap::new(),
            actions: None,
            auto_create: Some(true),
        };

        let result = execute_scenario(State(state), context, Json(request)).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_update_scenario_in_memory() {
        let state = Arc::new(AppState::new());
        let context = test_context(&["automation:read", "automation:write"]);
        let scenario_id = format!("scenario_update_{}", Uuid::new_v4().simple());

        let _ = create_scenario(
            State(state.clone()),
            context.clone(),
            Json(CreateScenarioRequest {
                scenario_id: Some(scenario_id.clone()),
                name: "Original".to_string(),
                description: Some("before".to_string()),
                enabled: Some(true),
                triggers: None,
                actions: None,
                metadata: HashMap::new(),
            }),
        )
        .await
        .expect("scenario created");

        let updated = update_scenario(
            State(state),
            context,
            Path(scenario_id),
            Json(UpdateScenarioRequest {
                name: Some("Updated".to_string()),
                description: Some("after".to_string()),
                enabled: Some(false),
                triggers: None,
                actions: None,
                metadata: Some(HashMap::from([(
                    "scope".to_string(),
                    serde_json::json!("test"),
                )])),
            }),
        )
        .await
        .expect("scenario updated")
        .0;

        assert_eq!(updated.name, "Updated");
        assert_eq!(updated.description.as_deref(), Some("after"));
        assert!(!updated.enabled);
        assert_eq!(updated.state, ScenarioState::Inactive);
        assert_eq!(
            updated.metadata.get("scope"),
            Some(&serde_json::json!("test"))
        );
    }

    #[tokio::test]
    async fn test_scenarios_require_scopes() {
        let state = Arc::new(AppState::new());

        let create_result = create_scenario(
            State(state.clone()),
            test_context(&["automation:read"]),
            Json(CreateScenarioRequest {
                scenario_id: Some(format!("scenario_denied_{}", Uuid::new_v4().simple())),
                name: "Denied".to_string(),
                description: None,
                enabled: Some(true),
                triggers: None,
                actions: None,
                metadata: HashMap::new(),
            }),
        )
        .await;
        assert!(create_result.is_err());

        let list_result = list_scenarios(State(state), test_context(&["device:read"])).await;
        assert!(list_result.is_err());
    }
}
