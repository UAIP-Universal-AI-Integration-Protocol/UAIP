//! Automation handlers for rules and workflows.

use axum::{
    extract::{Path, State},
    Extension, Json,
};
use chrono::{DateTime, Duration, Utc};
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use tracing::{error, warn};
use uaip_adapters::http::{HttpAdapter, HttpConfig};
use uaip_core::error::UaipError;
use uaip_orchestrator::rule_engine::{
    Action, ActionType, Condition, ConditionMode, EvaluationContext, Rule, RuleEngine,
};
use uaip_orchestrator::workflow::{
    StepState, Workflow, WorkflowEngine, WorkflowExecution, WorkflowState, WorkflowStep,
};
use uuid::Uuid;

use crate::{
    api::rest::{ApiResult, AppState},
    request_context::RequestContext,
};

lazy_static! {
    static ref RULE_ENGINE: Arc<RwLock<RuleEngine>> = Arc::new(RwLock::new(RuleEngine::new()));
    static ref WORKFLOW_ENGINE: Arc<RwLock<WorkflowEngine>> =
        Arc::new(RwLock::new(WorkflowEngine::new()));
}

#[derive(Debug, Deserialize)]
pub struct RuleUpsertRequest {
    pub name: String,
    pub description: Option<String>,
    pub enabled: Option<bool>,
    #[serde(default)]
    pub conditions: Vec<Condition>,
    #[serde(default)]
    pub actions: Vec<Action>,
    pub condition_mode: Option<ConditionMode>,
    pub priority: Option<i32>,
    pub cooldown_seconds: Option<u64>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct RuleListResponse {
    pub rules: Vec<Rule>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct RuleStateRequest {
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EvaluateRulesRequest {
    #[serde(default)]
    pub telemetry: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub device_states: HashMap<String, HashMap<String, serde_json::Value>>,
    pub execute_actions: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct TriggeredRule {
    pub id: String,
    pub name: String,
    pub priority: i32,
    pub actions_count: usize,
}

#[derive(Debug, Serialize)]
pub struct EvaluateRulesResponse {
    pub evaluated_at: String,
    pub total_triggered: usize,
    pub triggered_rules: Vec<TriggeredRule>,
    pub actions_attempted: usize,
    pub actions_failed: usize,
    pub action_errors: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct WorkflowUpsertRequest {
    pub name: String,
    pub description: Option<String>,
    pub version: Option<String>,
    pub enabled: Option<bool>,
    #[serde(default)]
    pub steps: Vec<WorkflowStep>,
    #[serde(default)]
    pub input_schema: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub output_schema: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct WorkflowListResponse {
    pub workflows: Vec<Workflow>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct WorkflowStateRequest {
    pub enabled: bool,
}

#[derive(Debug, Deserialize)]
pub struct StartWorkflowExecutionRequest {
    #[serde(default)]
    pub input: HashMap<String, serde_json::Value>,
    pub auto_run: Option<bool>,
    pub max_steps: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct RunExecutionRequest {
    pub max_steps: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct CleanupExecutionsRequest {
    pub older_than_seconds: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowExecutionResponse {
    pub execution_id: String,
    pub workflow_id: String,
    pub state: String,
    pub current_step_index: usize,
    pub steps_executed: usize,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct WorkflowExecutionListResponse {
    pub executions: Vec<WorkflowExecutionResponse>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct ExecutionProgressResponse {
    pub execution: WorkflowExecutionResponse,
    pub last_step_state: String,
}

#[derive(Debug, Serialize)]
pub struct CleanupExecutionsResponse {
    pub remaining_executions: usize,
    pub cleaned_at: String,
}

fn require_automation_read(context: &RequestContext) -> Result<(), UaipError> {
    context.require_scope("automation", "read")
}

fn require_automation_write(context: &RequestContext) -> Result<(), UaipError> {
    context.require_scope("automation", "write")
}

pub async fn create_rule(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<RuleUpsertRequest>,
) -> ApiResult<Json<Rule>> {
    require_automation_write(&context)?;

    if request.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter("name cannot be empty".to_string()).into());
    }

    let rule = Rule {
        id: Uuid::new_v4().to_string(),
        name: request.name,
        description: request.description,
        enabled: request.enabled.unwrap_or(true),
        conditions: request.conditions,
        actions: request.actions,
        condition_mode: request.condition_mode.unwrap_or(ConditionMode::All),
        priority: request.priority.unwrap_or(0),
        cooldown_seconds: request.cooldown_seconds,
        last_executed: None,
        metadata: request.metadata,
    };

    if let Some(pool) = state.db_pool.as_ref() {
        insert_rule_db(pool, context.tenant_id, &rule).await?;
    } else {
        let mut engine = RULE_ENGINE.write().await;
        engine.add_rule(rule.clone());
    }

    Ok(Json(rule))
}

pub async fn list_rules(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<RuleListResponse>> {
    require_automation_read(&context)?;

    let rules = if let Some(pool) = state.db_pool.as_ref() {
        list_rules_db(pool, context.tenant_id).await?
    } else {
        let engine = RULE_ENGINE.read().await;
        engine.get_all_rules().to_vec()
    };

    Ok(Json(RuleListResponse {
        total: rules.len(),
        rules,
    }))
}

pub async fn get_rule(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(rule_id): Path<String>,
) -> ApiResult<Json<Rule>> {
    require_automation_read(&context)?;

    let rule = if let Some(pool) = state.db_pool.as_ref() {
        get_rule_db(pool, context.tenant_id, &rule_id).await?
    } else {
        let engine = RULE_ENGINE.read().await;
        engine
            .get_rule(&rule_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Rule '{}' not found", rule_id)))?
    };

    Ok(Json(rule))
}

pub async fn update_rule(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(rule_id): Path<String>,
    Json(request): Json<RuleUpsertRequest>,
) -> ApiResult<Json<Rule>> {
    require_automation_write(&context)?;

    if request.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter("name cannot be empty".to_string()).into());
    }

    let updated = if let Some(pool) = state.db_pool.as_ref() {
        let previous = get_rule_db(pool, context.tenant_id, &rule_id).await?;
        let updated = Rule {
            id: rule_id.clone(),
            name: request.name,
            description: request.description,
            enabled: request.enabled.unwrap_or(previous.enabled),
            conditions: request.conditions,
            actions: request.actions,
            condition_mode: request.condition_mode.unwrap_or(previous.condition_mode),
            priority: request.priority.unwrap_or(previous.priority),
            cooldown_seconds: request.cooldown_seconds.or(previous.cooldown_seconds),
            last_executed: previous.last_executed,
            metadata: request.metadata,
        };
        update_rule_db(pool, context.tenant_id, &updated).await?;
        updated
    } else {
        let mut engine = RULE_ENGINE.write().await;
        let previous = engine
            .get_rule(&rule_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Rule '{}' not found", rule_id)))?;

        let updated = Rule {
            id: rule_id.clone(),
            name: request.name,
            description: request.description,
            enabled: request.enabled.unwrap_or(previous.enabled),
            conditions: request.conditions,
            actions: request.actions,
            condition_mode: request.condition_mode.unwrap_or(ConditionMode::All),
            priority: request.priority.unwrap_or(previous.priority),
            cooldown_seconds: request.cooldown_seconds.or(previous.cooldown_seconds),
            last_executed: previous.last_executed,
            metadata: request.metadata,
        };

        engine.update_rule(updated.clone())?;
        updated
    };

    Ok(Json(updated))
}

pub async fn delete_rule(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(rule_id): Path<String>,
) -> ApiResult<Json<bool>> {
    require_automation_write(&context)?;

    if let Some(pool) = state.db_pool.as_ref() {
        delete_rule_db(pool, context.tenant_id, &rule_id).await?;
    } else {
        let mut engine = RULE_ENGINE.write().await;
        if !engine.remove_rule(&rule_id) {
            return Err(UaipError::NotFound(format!("Rule '{}' not found", rule_id)).into());
        }
    }

    Ok(Json(true))
}

pub async fn set_rule_state(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(rule_id): Path<String>,
    Json(request): Json<RuleStateRequest>,
) -> ApiResult<Json<Rule>> {
    require_automation_write(&context)?;

    let rule = if let Some(pool) = state.db_pool.as_ref() {
        set_rule_state_db(pool, context.tenant_id, &rule_id, request.enabled).await?
    } else {
        let mut engine = RULE_ENGINE.write().await;
        let mut rule = engine
            .get_rule(&rule_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Rule '{}' not found", rule_id)))?;
        rule.enabled = request.enabled;
        engine.update_rule(rule.clone())?;
        rule
    };

    Ok(Json(rule))
}

pub async fn evaluate_rules(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<EvaluateRulesRequest>,
) -> ApiResult<Json<EvaluateRulesResponse>> {
    require_automation_write(&context)?;

    let response = evaluate_rules_internal(&state, context.tenant_id, request).await?;
    Ok(Json(response))
}

pub async fn create_workflow(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<WorkflowUpsertRequest>,
) -> ApiResult<Json<Workflow>> {
    require_automation_write(&context)?;

    if request.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter("name cannot be empty".to_string()).into());
    }
    if request.steps.is_empty() {
        return Err(UaipError::InvalidParameter(
            "workflow must contain at least one step".to_string(),
        )
        .into());
    }

    let now = Utc::now();
    let workflow = Workflow {
        id: Uuid::new_v4().to_string(),
        name: request.name,
        description: request.description,
        version: request.version.unwrap_or_else(|| "1.0.0".to_string()),
        enabled: request.enabled.unwrap_or(true),
        steps: request.steps,
        input_schema: request.input_schema,
        output_schema: request.output_schema,
        metadata: request.metadata,
        created_at: now,
        updated_at: now,
    };

    if let Some(pool) = state.db_pool.as_ref() {
        insert_workflow_db(pool, context.tenant_id, &workflow).await?;
    }

    let mut engine = WORKFLOW_ENGINE.write().await;
    if let Some(slot) = engine.get_workflow_mut(&workflow.id) {
        *slot = workflow.clone();
    } else {
        engine.register_workflow(workflow.clone())?;
    }

    Ok(Json(workflow))
}

pub async fn list_workflows(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<WorkflowListResponse>> {
    require_automation_read(&context)?;

    let workflows = if let Some(pool) = state.db_pool.as_ref() {
        list_workflows_db(pool, context.tenant_id).await?
    } else {
        let engine = WORKFLOW_ENGINE.read().await;
        engine.get_all_workflows().into_iter().cloned().collect()
    };

    Ok(Json(WorkflowListResponse {
        total: workflows.len(),
        workflows,
    }))
}

pub async fn get_workflow(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(workflow_id): Path<String>,
) -> ApiResult<Json<Workflow>> {
    require_automation_read(&context)?;

    let workflow = if let Some(pool) = state.db_pool.as_ref() {
        get_workflow_db(pool, context.tenant_id, &workflow_id).await?
    } else {
        let engine = WORKFLOW_ENGINE.read().await;
        engine
            .get_workflow(&workflow_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Workflow '{}' not found", workflow_id)))?
    };

    Ok(Json(workflow))
}

pub async fn update_workflow(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(workflow_id): Path<String>,
    Json(request): Json<WorkflowUpsertRequest>,
) -> ApiResult<Json<Workflow>> {
    require_automation_write(&context)?;

    if request.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter("name cannot be empty".to_string()).into());
    }
    if request.steps.is_empty() {
        return Err(UaipError::InvalidParameter(
            "workflow must contain at least one step".to_string(),
        )
        .into());
    }

    let updated = if let Some(pool) = state.db_pool.as_ref() {
        let existing = get_workflow_db(pool, context.tenant_id, &workflow_id).await?;
        let updated = Workflow {
            id: workflow_id.clone(),
            name: request.name,
            description: request.description,
            version: request.version.unwrap_or(existing.version),
            enabled: request.enabled.unwrap_or(existing.enabled),
            steps: request.steps,
            input_schema: request.input_schema,
            output_schema: request.output_schema,
            metadata: request.metadata,
            created_at: existing.created_at,
            updated_at: Utc::now(),
        };
        update_workflow_db(pool, context.tenant_id, &updated).await?;
        updated
    } else {
        let mut engine = WORKFLOW_ENGINE.write().await;
        let existing = engine
            .get_workflow(&workflow_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Workflow '{}' not found", workflow_id)))?;

        let updated = Workflow {
            id: workflow_id.clone(),
            name: request.name,
            description: request.description,
            version: request.version.unwrap_or(existing.version),
            enabled: request.enabled.unwrap_or(existing.enabled),
            steps: request.steps,
            input_schema: request.input_schema,
            output_schema: request.output_schema,
            metadata: request.metadata,
            created_at: existing.created_at,
            updated_at: Utc::now(),
        };

        if let Some(slot) = engine.get_workflow_mut(&workflow_id) {
            *slot = updated.clone();
        }
        updated
    };

    let mut engine = WORKFLOW_ENGINE.write().await;
    if let Some(slot) = engine.get_workflow_mut(&workflow_id) {
        *slot = updated.clone();
    } else {
        engine.register_workflow(updated.clone())?;
    }

    Ok(Json(updated))
}

pub async fn delete_workflow(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(workflow_id): Path<String>,
) -> ApiResult<Json<bool>> {
    require_automation_write(&context)?;

    if let Some(pool) = state.db_pool.as_ref() {
        delete_workflow_db(pool, context.tenant_id, &workflow_id).await?;
    }

    let mut engine = WORKFLOW_ENGINE.write().await;
    if engine.get_workflow(&workflow_id).is_some() {
        engine.unregister_workflow(&workflow_id)?;
    }

    Ok(Json(true))
}

pub async fn set_workflow_state(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(workflow_id): Path<String>,
    Json(request): Json<WorkflowStateRequest>,
) -> ApiResult<Json<Workflow>> {
    require_automation_write(&context)?;

    let workflow = if let Some(pool) = state.db_pool.as_ref() {
        set_workflow_state_db(pool, context.tenant_id, &workflow_id, request.enabled).await?
    } else {
        let mut engine = WORKFLOW_ENGINE.write().await;
        if request.enabled {
            engine.enable_workflow(&workflow_id)?;
        } else {
            engine.disable_workflow(&workflow_id)?;
        }
        engine
            .get_workflow(&workflow_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Workflow '{}' not found", workflow_id)))?
    };

    let mut engine = WORKFLOW_ENGINE.write().await;
    if let Some(slot) = engine.get_workflow_mut(&workflow_id) {
        *slot = workflow.clone();
    } else {
        engine.register_workflow(workflow.clone())?;
    }

    Ok(Json(workflow))
}

pub async fn start_workflow_execution(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(workflow_id): Path<String>,
    Json(request): Json<StartWorkflowExecutionRequest>,
) -> ApiResult<Json<WorkflowExecutionResponse>> {
    require_automation_write(&context)?;

    let execution = start_workflow_execution_internal(
        &state,
        context.tenant_id,
        &workflow_id,
        request.input,
        request.auto_run.unwrap_or(false),
        request.max_steps.unwrap_or(100),
    )
    .await?;

    Ok(Json(execution))
}

pub async fn list_workflow_executions(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<WorkflowExecutionListResponse>> {
    require_automation_read(&context)?;

    let mut executions: Vec<WorkflowExecutionResponse> = if let Some(pool) = state.db_pool.as_ref()
    {
        let rows = sqlx::query(
            "SELECT execution_data
             FROM workflow_executions
             WHERE tenant_id = $1
             ORDER BY started_at DESC
             LIMIT 500",
        )
        .bind(context.tenant_id)
        .fetch_all(pool)
        .await
        .map_err(|e| {
            error!("Failed to list workflow executions from DB: {}", e);
            UaipError::DatabaseError("Failed to list workflow executions".to_string())
        })?;

        rows.into_iter()
            .filter_map(|row| {
                let data: Result<serde_json::Value, _> = row.try_get("execution_data");
                data.ok()
                    .and_then(|value| serde_json::from_value::<WorkflowExecution>(value).ok())
            })
            .map(|execution| to_execution_response(&execution))
            .collect()
    } else {
        let engine = WORKFLOW_ENGINE.read().await;
        engine
            .get_active_executions()
            .into_iter()
            .map(to_execution_response)
            .collect()
    };

    executions.sort_by(|a, b| b.started_at.cmp(&a.started_at));
    Ok(Json(WorkflowExecutionListResponse {
        total: executions.len(),
        executions,
    }))
}

pub async fn get_workflow_execution(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(execution_id): Path<String>,
) -> ApiResult<Json<WorkflowExecutionResponse>> {
    require_automation_read(&context)?;

    {
        let engine = WORKFLOW_ENGINE.read().await;
        if let Some(execution) = engine.get_execution(&execution_id) {
            return Ok(Json(to_execution_response(execution)));
        }
    }

    if let Some(pool) = state.db_pool.as_ref() {
        let execution = get_workflow_execution_db(pool, context.tenant_id, &execution_id).await?;
        return Ok(Json(to_execution_response(&execution)));
    }

    Err(UaipError::NotFound(format!("Execution '{}' not found", execution_id)).into())
}

pub async fn execute_workflow_next_step(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(execution_id): Path<String>,
) -> ApiResult<Json<ExecutionProgressResponse>> {
    require_automation_write(&context)?;
    ensure_execution_in_engine(&state, context.tenant_id, &execution_id).await?;

    let (step_state, execution) = {
        let mut engine = WORKFLOW_ENGINE.write().await;
        let step_state = engine.execute_next_step(&execution_id)?;
        let execution = engine
            .get_execution(&execution_id)
            .cloned()
            .ok_or_else(|| {
                UaipError::NotFound(format!("Execution '{}' not found", execution_id))
            })?;
        (step_state, execution)
    };

    persist_workflow_execution_if_configured(&state, context.tenant_id, &execution).await?;

    Ok(Json(ExecutionProgressResponse {
        execution: to_execution_response(&execution),
        last_step_state: format!("{:?}", step_state).to_lowercase(),
    }))
}

pub async fn run_workflow_execution(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(execution_id): Path<String>,
    Json(request): Json<RunExecutionRequest>,
) -> ApiResult<Json<WorkflowExecutionResponse>> {
    require_automation_write(&context)?;
    ensure_execution_in_engine(&state, context.tenant_id, &execution_id).await?;

    let execution = {
        let mut engine = WORKFLOW_ENGINE.write().await;
        run_execution_to_completion(&mut engine, &execution_id, request.max_steps.unwrap_or(100))?;
        engine
            .get_execution(&execution_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Execution '{}' not found", execution_id)))?
    };

    persist_workflow_execution_if_configured(&state, context.tenant_id, &execution).await?;
    Ok(Json(to_execution_response(&execution)))
}

pub async fn pause_workflow_execution(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(execution_id): Path<String>,
) -> ApiResult<Json<WorkflowExecutionResponse>> {
    require_automation_write(&context)?;
    ensure_execution_in_engine(&state, context.tenant_id, &execution_id).await?;

    let execution = {
        let mut engine = WORKFLOW_ENGINE.write().await;
        engine.pause_execution(&execution_id)?;
        engine
            .get_execution(&execution_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Execution '{}' not found", execution_id)))?
    };

    persist_workflow_execution_if_configured(&state, context.tenant_id, &execution).await?;
    Ok(Json(to_execution_response(&execution)))
}

pub async fn resume_workflow_execution(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(execution_id): Path<String>,
) -> ApiResult<Json<WorkflowExecutionResponse>> {
    require_automation_write(&context)?;
    ensure_execution_in_engine(&state, context.tenant_id, &execution_id).await?;

    let execution = {
        let mut engine = WORKFLOW_ENGINE.write().await;
        engine.resume_execution(&execution_id)?;
        engine
            .get_execution(&execution_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Execution '{}' not found", execution_id)))?
    };

    persist_workflow_execution_if_configured(&state, context.tenant_id, &execution).await?;
    Ok(Json(to_execution_response(&execution)))
}

pub async fn cancel_workflow_execution(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(execution_id): Path<String>,
) -> ApiResult<Json<WorkflowExecutionResponse>> {
    require_automation_write(&context)?;
    ensure_execution_in_engine(&state, context.tenant_id, &execution_id).await?;

    let execution = {
        let mut engine = WORKFLOW_ENGINE.write().await;
        engine.cancel_execution(&execution_id)?;
        engine
            .get_execution(&execution_id)
            .cloned()
            .ok_or_else(|| UaipError::NotFound(format!("Execution '{}' not found", execution_id)))?
    };

    persist_workflow_execution_if_configured(&state, context.tenant_id, &execution).await?;
    Ok(Json(to_execution_response(&execution)))
}

pub async fn cleanup_workflow_executions(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CleanupExecutionsRequest>,
) -> ApiResult<Json<CleanupExecutionsResponse>> {
    require_automation_write(&context)?;

    let older_than_seconds = request.older_than_seconds.unwrap_or(3600);

    {
        let mut engine = WORKFLOW_ENGINE.write().await;
        engine.cleanup_executions(older_than_seconds);
    }

    let remaining_executions = if let Some(pool) = state.db_pool.as_ref() {
        let cutoff = Utc::now() - Duration::seconds(older_than_seconds);
        sqlx::query(
            "DELETE FROM workflow_executions
             WHERE tenant_id = $1
               AND completed_at IS NOT NULL
               AND completed_at < $2",
        )
        .bind(context.tenant_id)
        .bind(cutoff)
        .execute(pool)
        .await
        .map_err(|e| {
            error!("Failed to cleanup workflow executions in DB: {}", e);
            UaipError::DatabaseError("Failed to cleanup workflow executions".to_string())
        })?;

        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*)
             FROM workflow_executions
             WHERE tenant_id = $1
               AND (state IN ('running', 'paused') OR completed_at IS NULL)",
        )
        .bind(context.tenant_id)
        .fetch_one(pool)
        .await
        .map_err(|e| {
            error!("Failed to count workflow executions in DB: {}", e);
            UaipError::DatabaseError("Failed to count workflow executions".to_string())
        })? as usize
    } else {
        let engine = WORKFLOW_ENGINE.read().await;
        engine.get_active_executions().len()
    };

    Ok(Json(CleanupExecutionsResponse {
        remaining_executions,
        cleaned_at: Utc::now().to_rfc3339(),
    }))
}

pub(crate) async fn evaluate_rules_internal(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    request: EvaluateRulesRequest,
) -> Result<EvaluateRulesResponse, UaipError> {
    let context = EvaluationContext {
        telemetry: request.telemetry,
        device_states: request.device_states,
        timestamp: Utc::now(),
    };
    let execute_actions = request.execute_actions.unwrap_or(false);

    let (triggered_rules, actions_to_run): (Vec<TriggeredRule>, Vec<(String, Vec<Action>)>) =
        if let Some(pool) = state.db_pool.as_ref() {
            let rules = list_rules_db(pool, tenant_id).await?;
            let mut engine = RuleEngine::new();
            for rule in rules {
                engine.add_rule(rule);
            }

            let triggered_ids = engine.evaluate(&context);
            let mut descriptors = Vec::new();
            let mut actions = Vec::new();

            for id in triggered_ids {
                if let Some(rule) = engine.get_rule(&id) {
                    descriptors.push(TriggeredRule {
                        id: rule.id.clone(),
                        name: rule.name.clone(),
                        priority: rule.priority,
                        actions_count: rule.actions.len(),
                    });
                    actions.push((rule.id.clone(), rule.actions.clone()));
                }
            }

            for triggered in &descriptors {
                sqlx::query(
                    "UPDATE orchestration_rules
                     SET last_executed = NOW(), execution_count = execution_count + 1, updated_at = NOW()
                     WHERE id::text = $1 AND tenant_id = $2",
                )
                .bind(&triggered.id)
                .bind(tenant_id)
                .execute(pool)
                .await
                .map_err(|e| {
                    error!("Failed to update execution metadata for rule {}: {}", triggered.id, e);
                    UaipError::DatabaseError("Failed to update rule execution metadata".to_string())
                })?;
            }

            (descriptors, actions)
        } else {
            let mut engine = RULE_ENGINE.write().await;
            let triggered_ids = engine.evaluate(&context);
            let mut descriptors = Vec::new();
            let mut actions = Vec::new();

            for id in triggered_ids {
                if let Some(rule) = engine.get_rule(&id) {
                    descriptors.push(TriggeredRule {
                        id: rule.id.clone(),
                        name: rule.name.clone(),
                        priority: rule.priority,
                        actions_count: rule.actions.len(),
                    });
                    actions.push((rule.id.clone(), rule.actions.clone()));
                }
            }

            (descriptors, actions)
        };

    let mut actions_attempted = 0usize;
    let mut actions_failed = 0usize;
    let mut action_errors = Vec::new();

    if execute_actions {
        for (rule_id, actions) in actions_to_run {
            let (attempted, failed, errors) =
                execute_rule_actions(state, tenant_id, &rule_id, &actions).await;
            actions_attempted += attempted;
            actions_failed += failed;
            action_errors.extend(errors);
        }
    }

    Ok(EvaluateRulesResponse {
        evaluated_at: context.timestamp.to_rfc3339(),
        total_triggered: triggered_rules.len(),
        triggered_rules,
        actions_attempted,
        actions_failed,
        action_errors,
    })
}

pub(crate) async fn start_workflow_execution_internal(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    workflow_id: &str,
    input: HashMap<String, serde_json::Value>,
    auto_run: bool,
    max_steps: u32,
) -> Result<WorkflowExecutionResponse, UaipError> {
    ensure_workflow_in_engine(state, tenant_id, workflow_id).await?;

    let execution = {
        let mut engine = WORKFLOW_ENGINE.write().await;
        let execution_id = engine.start_execution(workflow_id, input)?;

        if auto_run {
            run_execution_to_completion(&mut engine, &execution_id, max_steps)?;
        }

        engine
            .get_execution(&execution_id)
            .cloned()
            .ok_or_else(|| UaipError::InternalError("Execution disappeared".to_string()))?
    };

    persist_workflow_execution_if_configured(state, tenant_id, &execution).await?;

    Ok(to_execution_response(&execution))
}

fn run_execution_to_completion(
    engine: &mut WorkflowEngine,
    execution_id: &str,
    max_steps: u32,
) -> Result<(), UaipError> {
    for _ in 0..max_steps {
        let state = engine
            .get_execution(execution_id)
            .map(|exec| exec.state.clone())
            .ok_or_else(|| {
                UaipError::NotFound(format!("Execution '{}' not found", execution_id))
            })?;

        if state != WorkflowState::Running {
            return Ok(());
        }

        let step_state = engine.execute_next_step(execution_id)?;
        if step_state == StepState::Failed {
            return Ok(());
        }
    }

    Err(UaipError::Timeout(format!(
        "Execution '{}' exceeded max_steps={}",
        execution_id, max_steps
    )))
}

fn to_execution_response(execution: &WorkflowExecution) -> WorkflowExecutionResponse {
    WorkflowExecutionResponse {
        execution_id: execution.id.clone(),
        workflow_id: execution.workflow_id.clone(),
        state: format!("{:?}", execution.state).to_lowercase(),
        current_step_index: execution.current_step_index,
        steps_executed: execution.step_history.len(),
        started_at: execution.started_at.to_rfc3339(),
        completed_at: execution.completed_at.map(|value| value.to_rfc3339()),
        error: execution.error.clone(),
    }
}

async fn ensure_workflow_in_engine(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    workflow_id: &str,
) -> Result<(), UaipError> {
    {
        let engine = WORKFLOW_ENGINE.read().await;
        if engine.get_workflow(workflow_id).is_some() {
            return Ok(());
        }
    }

    let pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::NotFound(format!("Workflow '{}' not found", workflow_id)))?;
    let workflow = get_workflow_db(pool, tenant_id, workflow_id).await?;

    let mut engine = WORKFLOW_ENGINE.write().await;
    if engine.get_workflow(workflow_id).is_none() {
        engine.register_workflow(workflow)?;
    }

    Ok(())
}

async fn ensure_execution_in_engine(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    execution_id: &str,
) -> Result<(), UaipError> {
    {
        let engine = WORKFLOW_ENGINE.read().await;
        if engine.get_execution(execution_id).is_some() {
            return Ok(());
        }
    }

    let pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::NotFound(format!("Execution '{}' not found", execution_id)))?;

    let execution = get_workflow_execution_db(pool, tenant_id, execution_id).await?;
    let workflow_id = execution.workflow_id.clone();

    ensure_workflow_in_engine(state, tenant_id, &workflow_id).await?;

    let mut engine = WORKFLOW_ENGINE.write().await;
    if engine.get_execution(execution_id).is_none() {
        engine.insert_execution(execution);
    }

    Ok(())
}

async fn persist_workflow_execution_if_configured(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    execution: &WorkflowExecution,
) -> Result<(), UaipError> {
    if let Some(pool) = state.db_pool.as_ref() {
        persist_workflow_execution_db(pool, tenant_id, execution).await?;
    }
    Ok(())
}

fn parse_condition_mode(value: &str) -> ConditionMode {
    match value.to_lowercase().as_str() {
        "any" => ConditionMode::Any,
        _ => ConditionMode::All,
    }
}

fn condition_mode_to_db(mode: &ConditionMode) -> &'static str {
    match mode {
        ConditionMode::All => "all",
        ConditionMode::Any => "any",
    }
}

fn map_to_json_object(map: &HashMap<String, serde_json::Value>) -> serde_json::Value {
    serde_json::Value::Object(
        map.iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
    )
}

fn u64_to_i32(value: u64, field: &str) -> Result<i32, UaipError> {
    if value > i32::MAX as u64 {
        return Err(UaipError::InvalidParameter(format!(
            "{} exceeds maximum supported value",
            field
        )));
    }
    Ok(value as i32)
}

async fn insert_rule_db(pool: &PgPool, tenant_id: Uuid, rule: &Rule) -> Result<(), UaipError> {
    let rule_uuid = Uuid::parse_str(&rule.id)
        .map_err(|_| UaipError::InvalidParameter("rule id must be a UUID".to_string()))?;
    let cooldown_seconds = match rule.cooldown_seconds {
        Some(value) => Some(u64_to_i32(value, "cooldown_seconds")?),
        None => None,
    };

    sqlx::query(
        "INSERT INTO orchestration_rules (
            id, tenant_id, name, description, enabled, rule_definition,
            condition_mode, priority, cooldown_seconds, last_executed
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(rule_uuid)
    .bind(tenant_id)
    .bind(&rule.name)
    .bind(&rule.description)
    .bind(rule.enabled)
    .bind(
        serde_json::to_value(rule)
            .map_err(|e| UaipError::InvalidMessage(format!("Failed to serialize rule: {}", e)))?,
    )
    .bind(condition_mode_to_db(&rule.condition_mode))
    .bind(rule.priority)
    .bind(cooldown_seconds)
    .bind(rule.last_executed)
    .execute(pool)
    .await
    .map_err(|e| {
        error!("Failed to insert rule {}: {}", rule.id, e);
        UaipError::DatabaseError("Failed to insert rule".to_string())
    })?;

    Ok(())
}

async fn list_rules_db(pool: &PgPool, tenant_id: Uuid) -> Result<Vec<Rule>, UaipError> {
    let rows = sqlx::query(
        "SELECT id::text AS id, name, description, enabled, condition_mode, priority,
                cooldown_seconds, last_executed, rule_definition
         FROM orchestration_rules
         WHERE tenant_id = $1
         ORDER BY priority DESC, created_at DESC",
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        error!("Failed to list rules: {}", e);
        UaipError::DatabaseError("Failed to list rules".to_string())
    })?;

    let mut rules = Vec::with_capacity(rows.len());
    for row in rows {
        let id: String = row
            .try_get("id")
            .map_err(|_| UaipError::InternalError("Invalid rule row".to_string()))?;
        let name: String = row
            .try_get("name")
            .map_err(|_| UaipError::InternalError("Invalid rule row".to_string()))?;
        let description: Option<String> = row.try_get("description").ok();
        let enabled: bool = row
            .try_get("enabled")
            .map_err(|_| UaipError::InternalError("Invalid rule row".to_string()))?;
        let condition_mode_raw: String = row
            .try_get("condition_mode")
            .unwrap_or_else(|_| "all".to_string());
        let priority: i32 = row.try_get("priority").unwrap_or(0);
        let cooldown_seconds: Option<i32> = row.try_get("cooldown_seconds").ok();
        let last_executed: Option<DateTime<Utc>> = row.try_get("last_executed").ok();
        let definition: serde_json::Value = row
            .try_get("rule_definition")
            .unwrap_or_else(|_| serde_json::json!({}));

        let conditions = serde_json::from_value::<Vec<Condition>>(
            definition
                .get("conditions")
                .cloned()
                .unwrap_or_else(|| serde_json::json!([])),
        )
        .unwrap_or_default();
        let actions = serde_json::from_value::<Vec<Action>>(
            definition
                .get("actions")
                .cloned()
                .unwrap_or_else(|| serde_json::json!([])),
        )
        .unwrap_or_default();

        let metadata = match definition.get("metadata") {
            Some(serde_json::Value::Object(obj)) => obj
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<HashMap<_, _>>(),
            _ => HashMap::new(),
        };

        rules.push(Rule {
            id,
            name,
            description,
            enabled,
            conditions,
            actions,
            condition_mode: parse_condition_mode(&condition_mode_raw),
            priority,
            cooldown_seconds: cooldown_seconds.map(|value| value as u64),
            last_executed,
            metadata,
        });
    }

    Ok(rules)
}

async fn get_rule_db(pool: &PgPool, tenant_id: Uuid, rule_id: &str) -> Result<Rule, UaipError> {
    let rules = list_rules_db(pool, tenant_id).await?;
    rules
        .into_iter()
        .find(|rule| rule.id == rule_id)
        .ok_or_else(|| UaipError::NotFound(format!("Rule '{}' not found", rule_id)))
}

async fn update_rule_db(pool: &PgPool, tenant_id: Uuid, rule: &Rule) -> Result<(), UaipError> {
    let cooldown_seconds = match rule.cooldown_seconds {
        Some(value) => Some(u64_to_i32(value, "cooldown_seconds")?),
        None => None,
    };

    let result = sqlx::query(
        "UPDATE orchestration_rules
         SET name = $1, description = $2, enabled = $3, rule_definition = $4,
             condition_mode = $5, priority = $6, cooldown_seconds = $7,
             last_executed = $8, updated_at = NOW()
         WHERE id::text = $9 AND tenant_id = $10",
    )
    .bind(&rule.name)
    .bind(&rule.description)
    .bind(rule.enabled)
    .bind(
        serde_json::to_value(rule)
            .map_err(|e| UaipError::InvalidMessage(format!("Failed to serialize rule: {}", e)))?,
    )
    .bind(condition_mode_to_db(&rule.condition_mode))
    .bind(rule.priority)
    .bind(cooldown_seconds)
    .bind(rule.last_executed)
    .bind(&rule.id)
    .bind(tenant_id)
    .execute(pool)
    .await
    .map_err(|e| {
        error!("Failed to update rule {}: {}", rule.id, e);
        UaipError::DatabaseError("Failed to update rule".to_string())
    })?;

    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!("Rule '{}' not found", rule.id)));
    }

    Ok(())
}

async fn delete_rule_db(pool: &PgPool, tenant_id: Uuid, rule_id: &str) -> Result<(), UaipError> {
    let result =
        sqlx::query("DELETE FROM orchestration_rules WHERE id::text = $1 AND tenant_id = $2")
            .bind(rule_id)
            .bind(tenant_id)
            .execute(pool)
            .await
            .map_err(|e| {
                error!("Failed to delete rule {}: {}", rule_id, e);
                UaipError::DatabaseError("Failed to delete rule".to_string())
            })?;

    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!("Rule '{}' not found", rule_id)));
    }

    Ok(())
}

async fn set_rule_state_db(
    pool: &PgPool,
    tenant_id: Uuid,
    rule_id: &str,
    enabled: bool,
) -> Result<Rule, UaipError> {
    let updated = sqlx::query(
        "UPDATE orchestration_rules
         SET enabled = $1, updated_at = NOW()
         WHERE id::text = $2 AND tenant_id = $3",
    )
    .bind(enabled)
    .bind(rule_id)
    .bind(tenant_id)
    .execute(pool)
    .await
    .map_err(|e| {
        error!("Failed to update rule state for {}: {}", rule_id, e);
        UaipError::DatabaseError("Failed to update rule state".to_string())
    })?;

    if updated.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!("Rule '{}' not found", rule_id)));
    }

    get_rule_db(pool, tenant_id, rule_id).await
}

async fn insert_workflow_db(
    pool: &PgPool,
    tenant_id: Uuid,
    workflow: &Workflow,
) -> Result<(), UaipError> {
    let workflow_uuid = Uuid::parse_str(&workflow.id)
        .map_err(|_| UaipError::InvalidParameter("workflow id must be a UUID".to_string()))?;

    sqlx::query(
        "INSERT INTO workflows (
            id, tenant_id, name, description, workflow_definition, enabled, state, execution_context
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(workflow_uuid)
    .bind(tenant_id)
    .bind(&workflow.name)
    .bind(&workflow.description)
    .bind(
        serde_json::to_value(workflow).map_err(|e| {
            UaipError::InvalidMessage(format!("Failed to serialize workflow: {}", e))
        })?,
    )
    .bind(workflow.enabled)
    .bind("pending")
    .bind(serde_json::json!({}))
    .execute(pool)
    .await
    .map_err(|e| {
        error!("Failed to insert workflow {}: {}", workflow.id, e);
        UaipError::DatabaseError("Failed to insert workflow".to_string())
    })?;

    Ok(())
}

async fn list_workflows_db(pool: &PgPool, tenant_id: Uuid) -> Result<Vec<Workflow>, UaipError> {
    let rows = sqlx::query(
        "SELECT id::text AS id, name, description, enabled, workflow_definition, created_at
         FROM workflows
         WHERE tenant_id = $1
         ORDER BY created_at DESC",
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        error!("Failed to list workflows: {}", e);
        UaipError::DatabaseError("Failed to list workflows".to_string())
    })?;

    let mut workflows = Vec::with_capacity(rows.len());
    for row in rows {
        let id: String = row
            .try_get("id")
            .map_err(|_| UaipError::InternalError("Invalid workflow row".to_string()))?;
        let name: String = row
            .try_get("name")
            .map_err(|_| UaipError::InternalError("Invalid workflow row".to_string()))?;
        let description: Option<String> = row.try_get("description").ok();
        let enabled: bool = row.try_get("enabled").unwrap_or(true);
        let created_at: DateTime<Utc> = row.try_get("created_at").unwrap_or_else(|_| Utc::now());
        let definition: serde_json::Value = row
            .try_get("workflow_definition")
            .unwrap_or_else(|_| serde_json::json!({}));

        let version = definition
            .get("version")
            .and_then(|value| value.as_str())
            .unwrap_or("1.0.0")
            .to_string();
        let steps = serde_json::from_value::<Vec<WorkflowStep>>(
            definition
                .get("steps")
                .cloned()
                .unwrap_or_else(|| serde_json::json!([])),
        )
        .unwrap_or_default();

        let input_schema = match definition.get("input_schema") {
            Some(serde_json::Value::Object(obj)) => obj
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<HashMap<_, _>>(),
            _ => HashMap::new(),
        };
        let output_schema = match definition.get("output_schema") {
            Some(serde_json::Value::Object(obj)) => obj
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<HashMap<_, _>>(),
            _ => HashMap::new(),
        };
        let metadata = match definition.get("metadata") {
            Some(serde_json::Value::Object(obj)) => obj
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<HashMap<_, _>>(),
            _ => HashMap::new(),
        };
        let updated_at = definition
            .get("updated_at")
            .cloned()
            .and_then(|value| serde_json::from_value::<DateTime<Utc>>(value).ok())
            .unwrap_or(created_at);

        workflows.push(Workflow {
            id,
            name,
            description,
            version,
            enabled,
            steps,
            input_schema,
            output_schema,
            metadata,
            created_at,
            updated_at,
        });
    }

    Ok(workflows)
}

async fn get_workflow_db(
    pool: &PgPool,
    tenant_id: Uuid,
    workflow_id: &str,
) -> Result<Workflow, UaipError> {
    let workflows = list_workflows_db(pool, tenant_id).await?;
    workflows
        .into_iter()
        .find(|workflow| workflow.id == workflow_id)
        .ok_or_else(|| UaipError::NotFound(format!("Workflow '{}' not found", workflow_id)))
}

async fn update_workflow_db(
    pool: &PgPool,
    tenant_id: Uuid,
    workflow: &Workflow,
) -> Result<(), UaipError> {
    let result =
        sqlx::query(
            "UPDATE workflows
         SET name = $1, description = $2, workflow_definition = $3, enabled = $4
         WHERE id::text = $5 AND tenant_id = $6",
        )
        .bind(&workflow.name)
        .bind(&workflow.description)
        .bind(serde_json::to_value(workflow).map_err(|e| {
            UaipError::InvalidMessage(format!("Failed to serialize workflow: {}", e))
        })?)
        .bind(workflow.enabled)
        .bind(&workflow.id)
        .bind(tenant_id)
        .execute(pool)
        .await
        .map_err(|e| {
            error!("Failed to update workflow {}: {}", workflow.id, e);
            UaipError::DatabaseError("Failed to update workflow".to_string())
        })?;

    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!(
            "Workflow '{}' not found",
            workflow.id
        )));
    }

    Ok(())
}

async fn delete_workflow_db(
    pool: &PgPool,
    tenant_id: Uuid,
    workflow_id: &str,
) -> Result<(), UaipError> {
    let result = sqlx::query("DELETE FROM workflows WHERE id::text = $1 AND tenant_id = $2")
        .bind(workflow_id)
        .bind(tenant_id)
        .execute(pool)
        .await
        .map_err(|e| {
            error!("Failed to delete workflow {}: {}", workflow_id, e);
            UaipError::DatabaseError("Failed to delete workflow".to_string())
        })?;

    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!(
            "Workflow '{}' not found",
            workflow_id
        )));
    }

    Ok(())
}

async fn set_workflow_state_db(
    pool: &PgPool,
    tenant_id: Uuid,
    workflow_id: &str,
    enabled: bool,
) -> Result<Workflow, UaipError> {
    let result =
        sqlx::query("UPDATE workflows SET enabled = $1 WHERE id::text = $2 AND tenant_id = $3")
            .bind(enabled)
            .bind(workflow_id)
            .bind(tenant_id)
            .execute(pool)
            .await
            .map_err(|e| {
                error!("Failed to set workflow state for {}: {}", workflow_id, e);
                UaipError::DatabaseError("Failed to set workflow state".to_string())
            })?;

    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!(
            "Workflow '{}' not found",
            workflow_id
        )));
    }

    get_workflow_db(pool, tenant_id, workflow_id).await
}

async fn persist_workflow_execution_db(
    pool: &PgPool,
    tenant_id: Uuid,
    execution: &WorkflowExecution,
) -> Result<(), UaipError> {
    sqlx::query(
        "INSERT INTO workflow_executions (
            id, tenant_id, workflow_id, state, execution_data, started_at, completed_at, updated_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, NOW())
         ON CONFLICT (id) DO UPDATE SET
            tenant_id = EXCLUDED.tenant_id,
            workflow_id = EXCLUDED.workflow_id,
            state = EXCLUDED.state,
            execution_data = EXCLUDED.execution_data,
            completed_at = EXCLUDED.completed_at,
            updated_at = NOW()",
    )
    .bind(&execution.id)
    .bind(tenant_id)
    .bind(&execution.workflow_id)
    .bind(format!("{:?}", execution.state).to_lowercase())
    .bind(serde_json::to_value(execution).map_err(|e| {
        UaipError::InvalidMessage(format!("Failed to serialize workflow execution: {}", e))
    })?)
    .bind(execution.started_at)
    .bind(execution.completed_at)
    .execute(pool)
    .await
    .map_err(|e| {
        error!(
            "Failed to persist workflow execution {}: {}",
            execution.id, e
        );
        UaipError::DatabaseError("Failed to persist workflow execution".to_string())
    })?;

    Ok(())
}

async fn get_workflow_execution_db(
    pool: &PgPool,
    tenant_id: Uuid,
    execution_id: &str,
) -> Result<WorkflowExecution, UaipError> {
    let row = sqlx::query(
        "SELECT execution_data
         FROM workflow_executions
         WHERE id = $1 AND tenant_id = $2",
    )
    .bind(execution_id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| {
        error!("Failed to fetch workflow execution {}: {}", execution_id, e);
        UaipError::DatabaseError("Failed to fetch workflow execution".to_string())
    })?
    .ok_or_else(|| UaipError::NotFound(format!("Execution '{}' not found", execution_id)))?;

    let data: serde_json::Value = row
        .try_get("execution_data")
        .map_err(|_| UaipError::InternalError("Invalid workflow execution row".to_string()))?;

    serde_json::from_value::<WorkflowExecution>(data).map_err(|e| {
        UaipError::InvalidMessage(format!("Failed to decode workflow execution: {}", e))
    })
}

async fn execute_rule_actions(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    rule_id: &str,
    actions: &[Action],
) -> (usize, usize, Vec<String>) {
    let mut attempted = 0usize;
    let mut failed = 0usize;
    let mut errors = Vec::new();

    for action in actions {
        attempted += 1;
        if let Err(error) = execute_rule_action(state, tenant_id, rule_id, action).await {
            failed += 1;
            errors.push(format!(
                "rule={} action={:?}: {}",
                rule_id, action.action_type, error
            ));
        }
    }

    (attempted, failed, errors)
}

async fn execute_rule_action(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    rule_id: &str,
    action: &Action,
) -> Result<(), UaipError> {
    match action.action_type {
        ActionType::SendCommand => {
            execute_send_command_action(state, tenant_id, rule_id, action).await
        }
        ActionType::UpdateConfig => {
            execute_update_config_action(state, tenant_id, rule_id, action).await
        }
        ActionType::SendNotification | ActionType::LogEvent => {
            write_audit_action(
                state,
                tenant_id,
                "automation_rule",
                rule_id,
                action,
                true,
                None,
            )
            .await
        }
        ActionType::TriggerWebhook => {
            execute_webhook_action(state, tenant_id, rule_id, action).await
        }
        ActionType::ExecuteRule => {
            write_audit_action(
                state,
                tenant_id,
                "automation_rule",
                rule_id,
                action,
                true,
                Some("execute_rule acknowledged".to_string()),
            )
            .await
        }
    }
}

async fn execute_send_command_action(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    rule_id: &str,
    action: &Action,
) -> Result<(), UaipError> {
    let device_id = action
        .device_id
        .clone()
        .or_else(|| {
            action
                .parameters
                .get("device_id")
                .and_then(|value| value.as_str().map(|s| s.to_string()))
        })
        .ok_or_else(|| {
            UaipError::InvalidParameter("send_command requires device_id".to_string())
        })?;

    let command = action
        .parameters
        .get("command")
        .and_then(|value| value.as_str())
        .or_else(|| {
            action
                .parameters
                .get("action")
                .and_then(|value| value.as_str())
        })
        .unwrap_or("execute")
        .to_string();

    let payload = action
        .parameters
        .get("payload")
        .cloned()
        .unwrap_or_else(|| map_to_json_object(&action.parameters));

    let message_id = format!("auto_msg_{}", Uuid::new_v4());
    let correlation_id = Uuid::new_v4().to_string();

    if let Some(pool) = state.db_pool.as_ref() {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM devices WHERE device_id = $1 AND tenant_id = $2)",
        )
        .bind(&device_id)
        .bind(tenant_id)
        .fetch_one(pool)
        .await
        .map_err(|e| {
            error!(
                "Failed to validate device {} before command send: {}",
                device_id, e
            );
            UaipError::DatabaseError("Failed to validate device".to_string())
        })?;

        if !exists {
            return Err(UaipError::NotFound(format!(
                "Device '{}' not found",
                device_id
            )));
        }

        sqlx::query(
            "INSERT INTO message_log (
                id, tenant_id, message_id, correlation_id, sender_id, recipient_id,
                action, qos_level, priority, status, payload
             )
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(Uuid::new_v4())
        .bind(tenant_id)
        .bind(&message_id)
        .bind(&correlation_id)
        .bind(format!("automation:rule:{}", rule_id))
        .bind(&device_id)
        .bind(&command)
        .bind(1_i16)
        .bind("high")
        .bind("queued")
        .bind(payload.clone())
        .execute(pool)
        .await
        .map_err(|e| {
            error!("Failed to persist automation command {}: {}", message_id, e);
            UaipError::DatabaseError("Failed to persist automation command".to_string())
        })?;
    }

    if let Some(nats_client) = state.nats_client.as_ref() {
        let subject = format!("uaip.device.{}", device_id);
        let outbound = serde_json::json!({
            "type": "command",
            "message_id": message_id,
            "correlation_id": correlation_id,
            "device_id": device_id,
            "action": command,
            "parameters": payload,
            "timestamp": Utc::now().to_rfc3339(),
            "source": format!("rule:{}", rule_id)
        });

        let bytes = serde_json::to_vec(&outbound).map_err(|e| {
            UaipError::InvalidMessage(format!("Failed to serialize outbound command: {}", e))
        })?;

        nats_client
            .publish(subject, bytes.into())
            .await
            .map_err(|e| {
                UaipError::ConnectionError(format!("Failed to publish command to NATS: {}", e))
            })?;
    }

    Ok(())
}

async fn execute_update_config_action(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    _rule_id: &str,
    action: &Action,
) -> Result<(), UaipError> {
    let device_id = action
        .device_id
        .clone()
        .or_else(|| {
            action
                .parameters
                .get("device_id")
                .and_then(|value| value.as_str().map(|s| s.to_string()))
        })
        .ok_or_else(|| {
            UaipError::InvalidParameter("update_config requires device_id".to_string())
        })?;

    let configuration = action
        .parameters
        .get("configuration")
        .cloned()
        .unwrap_or_else(|| {
            let mut params = action.parameters.clone();
            params.remove("device_id");
            map_to_json_object(&params)
        });

    let pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let result = sqlx::query(
        "UPDATE devices
         SET configuration = COALESCE(configuration, '{}'::jsonb) || $1::jsonb,
             last_seen = NOW()
         WHERE device_id = $2 AND tenant_id = $3",
    )
    .bind(configuration)
    .bind(&device_id)
    .bind(tenant_id)
    .execute(pool)
    .await
    .map_err(|e| {
        error!("Failed to update device {} config: {}", device_id, e);
        UaipError::DatabaseError("Failed to update device configuration".to_string())
    })?;

    if result.rows_affected() == 0 {
        return Err(UaipError::NotFound(format!(
            "Device '{}' not found",
            device_id
        )));
    }

    Ok(())
}

async fn execute_webhook_action(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    rule_id: &str,
    action: &Action,
) -> Result<(), UaipError> {
    let url = action
        .parameters
        .get("url")
        .or_else(|| action.parameters.get("webhook_url"))
        .and_then(|value| value.as_str())
        .ok_or_else(|| UaipError::InvalidParameter("trigger_webhook requires url".to_string()))?
        .to_string();

    let payload = action
        .parameters
        .get("payload")
        .cloned()
        .unwrap_or_else(|| map_to_json_object(&action.parameters));

    let adapter = HttpAdapter::new(HttpConfig {
        base_url: url.clone(),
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

    write_audit_action(
        state,
        tenant_id,
        "automation_rule",
        rule_id,
        action,
        true,
        Some(format!("Webhook delivered to {}", url)),
    )
    .await
}

async fn write_audit_action(
    state: &Arc<AppState>,
    tenant_id: Uuid,
    entity_type: &str,
    entity_id: &str,
    action: &Action,
    success: bool,
    note: Option<String>,
) -> Result<(), UaipError> {
    if let Some(pool) = state.db_pool.as_ref() {
        let metadata = serde_json::json!({
            "entity_id": entity_id,
            "action_type": action.action_type,
            "parameters": action.parameters,
            "device_id": action.device_id,
            "note": note,
        });

        sqlx::query(
            "INSERT INTO audit_log (
                id, tenant_id, timestamp, entity_id, entity_type, action, success, error_message, metadata
             ) VALUES ($1, $2, NOW(), $3, $4, $5, $6, $7, $8)",
        )
        .bind(Uuid::new_v4())
        .bind(tenant_id)
        .bind(None::<Uuid>)
        .bind(entity_type)
        .bind(format!("automation::{:?}", action.action_type).to_lowercase())
        .bind(success)
        .bind(if success {
            None::<String>
        } else {
            note.clone()
        })
        .bind(metadata)
        .execute(pool)
        .await
        .map_err(|e| {
            error!("Failed to write audit action: {}", e);
            UaipError::DatabaseError("Failed to write audit log".to_string())
        })?;
    } else {
        warn!(
            "Audit action skipped (db not configured): entity_type={} entity_id={} action={:?}",
            entity_type, entity_id, action.action_type
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uaip_orchestrator::rule_engine::{ActionType, Operator};
    use uaip_orchestrator::workflow::StepType;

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

    #[tokio::test]
    async fn test_rule_lifecycle() {
        let state = Arc::new(AppState::new());
        let context = test_context(&["automation:read", "automation:write"]);

        let created = create_rule(
            State(state.clone()),
            context.clone(),
            Json(RuleUpsertRequest {
                name: "High temp".to_string(),
                description: None,
                enabled: Some(true),
                conditions: vec![Condition {
                    field: "temperature".to_string(),
                    operator: Operator::GreaterThan,
                    value: serde_json::json!(30),
                    device_id: None,
                }],
                actions: vec![Action {
                    action_type: ActionType::SendNotification,
                    device_id: None,
                    parameters: HashMap::new(),
                }],
                condition_mode: Some(ConditionMode::All),
                priority: Some(10),
                cooldown_seconds: None,
                metadata: HashMap::new(),
            }),
        )
        .await
        .expect("create rule")
        .0;

        let listed = list_rules(State(state.clone()), context.clone())
            .await
            .expect("list rules")
            .0;
        assert!(listed.rules.iter().any(|rule| rule.id == created.id));

        let eval = evaluate_rules(
            State(state),
            context,
            Json(EvaluateRulesRequest {
                telemetry: HashMap::from([("temperature".to_string(), serde_json::json!(42))]),
                device_states: HashMap::new(),
                execute_actions: Some(false),
            }),
        )
        .await
        .expect("evaluate rules")
        .0;

        assert!(eval
            .triggered_rules
            .iter()
            .any(|triggered| triggered.id == created.id));
    }

    #[tokio::test]
    async fn test_workflow_execution_run() {
        let state = Arc::new(AppState::new());
        let context = test_context(&["automation:read", "automation:write"]);

        let created = create_workflow(
            State(state.clone()),
            context.clone(),
            Json(WorkflowUpsertRequest {
                name: "test-workflow".to_string(),
                description: None,
                version: None,
                enabled: Some(true),
                steps: vec![WorkflowStep {
                    id: "step_1".to_string(),
                    name: "action".to_string(),
                    step_type: StepType::Action,
                    config: HashMap::new(),
                    children: vec![],
                    condition: None,
                    max_retries: 0,
                    timeout_seconds: None,
                    on_error: "fail".to_string(),
                }],
                input_schema: HashMap::new(),
                output_schema: HashMap::new(),
                metadata: HashMap::new(),
            }),
        )
        .await
        .expect("create workflow")
        .0;

        let execution = start_workflow_execution(
            State(state.clone()),
            context.clone(),
            Path(created.id.clone()),
            Json(StartWorkflowExecutionRequest {
                input: HashMap::new(),
                auto_run: Some(true),
                max_steps: Some(10),
            }),
        )
        .await
        .expect("start execution")
        .0;

        assert_eq!(execution.state, "completed");
        assert_eq!(execution.steps_executed, 1);

        let fetched = get_workflow_execution(State(state), context, Path(execution.execution_id))
            .await
            .expect("get execution")
            .0;
        assert_eq!(fetched.state, "completed");
    }

    #[tokio::test]
    async fn test_automation_requires_scopes() {
        let state = Arc::new(AppState::new());

        let create_result = create_rule(
            State(state.clone()),
            test_context(&["automation:read"]),
            Json(RuleUpsertRequest {
                name: "denied".to_string(),
                description: None,
                enabled: Some(true),
                conditions: vec![],
                actions: vec![],
                condition_mode: Some(ConditionMode::All),
                priority: Some(0),
                cooldown_seconds: None,
                metadata: HashMap::new(),
            }),
        )
        .await;
        assert!(create_result.is_err());

        let list_result = list_rules(State(state), test_context(&["device:read"])).await;
        assert!(list_result.is_err());
    }
}
