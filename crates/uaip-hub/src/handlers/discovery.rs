use std::str::FromStr;
use std::sync::Arc;

use axum::{
    extract::{Extension, Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use uaip_core::error::UaipError;

use crate::{
    api::rest::{ApiResult, AppState},
    discovery_runtime::{
        approve_candidate, create_profile, delete_profile, dispatch_scan, get_candidate,
        get_profile, get_run, ignore_candidate, list_candidates, list_profiles, list_runs,
        supported_protocols, update_profile, ApprovalResult, ApproveCandidateInput,
        CandidateFilters, DiscoveryCandidateRecord, DiscoveryProfileRecord, DiscoveryProtocol,
        DiscoveryProtocolDescriptor, DiscoveryRunRecord, NewDiscoveryProfile, ScanDispatchResult,
        UpdateDiscoveryProfile,
    },
    request_context::RequestContext,
};

#[derive(Debug, Serialize)]
pub struct DiscoveryProtocolListResponse {
    pub protocols: Vec<DiscoveryProtocolDescriptor>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct DiscoveryProfileListResponse {
    pub profiles: Vec<DiscoveryProfileRecord>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct DiscoveryRunListResponse {
    pub runs: Vec<DiscoveryRunRecord>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct DiscoveryCandidateListResponse {
    pub candidates: Vec<DiscoveryCandidateRecord>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct DiscoveryScanDispatchResponse {
    pub run: DiscoveryRunRecord,
}

#[derive(Debug, Serialize)]
pub struct DeleteDiscoveryProfileResponse {
    pub success: bool,
}

#[derive(Debug, Serialize)]
pub struct IgnoreDiscoveryCandidateResponse {
    pub candidate: DiscoveryCandidateRecord,
}

#[derive(Debug, Deserialize)]
pub struct CreateDiscoveryProfileRequest {
    pub name: String,
    pub protocol: DiscoveryProtocol,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    pub config: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDiscoveryProfileRequest {
    pub name: String,
    pub enabled: bool,
    pub config: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct DiscoveryRunQuery {
    #[serde(default)]
    pub profile_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct DiscoveryCandidateQuery {
    #[serde(default)]
    pub run_id: Option<Uuid>,
    #[serde(default)]
    pub profile_id: Option<Uuid>,
    #[serde(default)]
    pub protocol: Option<String>,
    #[serde(default)]
    pub approval_state: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ApproveDiscoveryCandidateRequest {
    #[serde(default)]
    pub device_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub device_type: Option<String>,
    #[serde(default)]
    pub merge_metadata: Option<serde_json::Value>,
    #[serde(default)]
    pub initial_configuration: Option<serde_json::Value>,
}

fn default_enabled() -> bool {
    true
}

fn require_discovery_read(context: &RequestContext) -> Result<(), UaipError> {
    context.require_scope("device", "read")
}

fn require_discovery_write(context: &RequestContext) -> Result<(), UaipError> {
    context.require_scope("device", "write")
}

fn db_pool_from_state(state: &AppState) -> Result<&sqlx::PgPool, UaipError> {
    state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))
}

pub async fn list_supported_protocols(
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<DiscoveryProtocolListResponse>> {
    require_discovery_read(&context)?;

    let protocols = supported_protocols();
    Ok(Json(DiscoveryProtocolListResponse {
        total: protocols.len(),
        protocols,
    }))
}

pub async fn list_discovery_profiles(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<DiscoveryProfileListResponse>> {
    require_discovery_read(&context)?;

    let profiles = list_profiles(db_pool_from_state(&state)?, context.tenant_id).await?;
    Ok(Json(DiscoveryProfileListResponse {
        total: profiles.len(),
        profiles,
    }))
}

pub async fn create_discovery_profile(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CreateDiscoveryProfileRequest>,
) -> ApiResult<Json<DiscoveryProfileRecord>> {
    require_discovery_write(&context)?;

    let profile = create_profile(
        db_pool_from_state(&state)?,
        context.tenant_id,
        NewDiscoveryProfile {
            name: request.name,
            protocol: request.protocol,
            enabled: request.enabled,
            config: request.config,
        },
    )
    .await?;

    Ok(Json(profile))
}

pub async fn get_discovery_profile(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(profile_id): Path<Uuid>,
) -> ApiResult<Json<DiscoveryProfileRecord>> {
    require_discovery_read(&context)?;

    let profile = get_profile(db_pool_from_state(&state)?, context.tenant_id, profile_id).await?;
    Ok(Json(profile))
}

pub async fn update_discovery_profile(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(profile_id): Path<Uuid>,
    Json(request): Json<UpdateDiscoveryProfileRequest>,
) -> ApiResult<Json<DiscoveryProfileRecord>> {
    require_discovery_write(&context)?;

    let profile = update_profile(
        db_pool_from_state(&state)?,
        context.tenant_id,
        profile_id,
        UpdateDiscoveryProfile {
            name: request.name,
            enabled: request.enabled,
            config: request.config,
        },
    )
    .await?;

    Ok(Json(profile))
}

pub async fn delete_discovery_profile(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(profile_id): Path<Uuid>,
) -> ApiResult<Json<DeleteDiscoveryProfileResponse>> {
    require_discovery_write(&context)?;

    delete_profile(db_pool_from_state(&state)?, context.tenant_id, profile_id).await?;
    Ok(Json(DeleteDiscoveryProfileResponse { success: true }))
}

pub async fn start_discovery_scan(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(profile_id): Path<Uuid>,
) -> ApiResult<Json<DiscoveryScanDispatchResponse>> {
    require_discovery_write(&context)?;

    let dispatch = dispatch_scan(
        Arc::clone(&state),
        context.tenant_id,
        context.subject_id.clone(),
        profile_id,
    )
    .await?;

    Ok(Json(to_dispatch_response(dispatch)))
}

pub async fn list_discovery_runs(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Query(query): Query<DiscoveryRunQuery>,
) -> ApiResult<Json<DiscoveryRunListResponse>> {
    require_discovery_read(&context)?;

    let runs = list_runs(
        db_pool_from_state(&state)?,
        context.tenant_id,
        query.profile_id,
    )
    .await?;
    Ok(Json(DiscoveryRunListResponse {
        total: runs.len(),
        runs,
    }))
}

pub async fn get_discovery_run(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(run_id): Path<Uuid>,
) -> ApiResult<Json<DiscoveryRunRecord>> {
    require_discovery_read(&context)?;

    let run = get_run(db_pool_from_state(&state)?, context.tenant_id, run_id).await?;
    Ok(Json(run))
}

pub async fn list_run_candidates(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(run_id): Path<Uuid>,
) -> ApiResult<Json<DiscoveryCandidateListResponse>> {
    require_discovery_read(&context)?;

    let candidates = list_candidates(
        db_pool_from_state(&state)?,
        context.tenant_id,
        CandidateFilters {
            run_id: Some(run_id),
            profile_id: None,
            protocol: None,
            approval_state: None,
        },
    )
    .await?;

    Ok(Json(DiscoveryCandidateListResponse {
        total: candidates.len(),
        candidates,
    }))
}

pub async fn list_discovery_candidates(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Query(query): Query<DiscoveryCandidateQuery>,
) -> ApiResult<Json<DiscoveryCandidateListResponse>> {
    require_discovery_read(&context)?;

    let protocol = query
        .protocol
        .as_deref()
        .map(DiscoveryProtocol::from_str)
        .transpose()?;

    let candidates = list_candidates(
        db_pool_from_state(&state)?,
        context.tenant_id,
        CandidateFilters {
            run_id: query.run_id,
            profile_id: query.profile_id,
            protocol,
            approval_state: query.approval_state,
        },
    )
    .await?;

    Ok(Json(DiscoveryCandidateListResponse {
        total: candidates.len(),
        candidates,
    }))
}

pub async fn get_discovery_candidate(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(candidate_id): Path<Uuid>,
) -> ApiResult<Json<DiscoveryCandidateRecord>> {
    require_discovery_read(&context)?;

    let candidate =
        get_candidate(db_pool_from_state(&state)?, context.tenant_id, candidate_id).await?;
    Ok(Json(candidate))
}

pub async fn approve_discovery_candidate(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(candidate_id): Path<Uuid>,
    Json(request): Json<ApproveDiscoveryCandidateRequest>,
) -> ApiResult<Json<ApprovalResult>> {
    require_discovery_write(&context)?;

    let result = approve_candidate(
        db_pool_from_state(&state)?,
        context.tenant_id,
        candidate_id,
        ApproveCandidateInput {
            device_id: request.device_id,
            name: request.name,
            device_type: request.device_type,
            merge_metadata: request.merge_metadata,
            initial_configuration: request.initial_configuration,
        },
    )
    .await?;

    Ok(Json(result))
}

pub async fn ignore_discovery_candidate(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(candidate_id): Path<Uuid>,
) -> ApiResult<Json<IgnoreDiscoveryCandidateResponse>> {
    require_discovery_write(&context)?;

    let candidate =
        ignore_candidate(db_pool_from_state(&state)?, context.tenant_id, candidate_id).await?;
    Ok(Json(IgnoreDiscoveryCandidateResponse { candidate }))
}

fn to_dispatch_response(dispatch: ScanDispatchResult) -> DiscoveryScanDispatchResponse {
    DiscoveryScanDispatchResponse { run: dispatch.run }
}
