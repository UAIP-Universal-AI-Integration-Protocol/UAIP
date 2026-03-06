use std::sync::Arc;

use axum::{
    extract::{Extension, Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use uaip_core::error::UaipError;

use crate::{
    api::rest::{ApiResult, AppState},
    request_context::RequestContext,
};

#[derive(Debug, Deserialize)]
pub struct CreateTenantRequest {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub settings: serde_json::Value,
}

#[derive(Debug, Serialize, FromRow)]
pub struct TenantInfo {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub status: String,
    pub settings: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct TenantListResponse {
    pub tenants: Vec<TenantInfo>,
    pub total: usize,
}

pub async fn list_tenants(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<TenantListResponse>> {
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let tenants = if context.is_admin() {
        sqlx::query_as::<_, TenantInfo>(
            "SELECT id, slug, name, status, settings, created_at
             FROM tenants
             ORDER BY created_at DESC",
        )
        .fetch_all(db_pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to list tenants: {}", e);
            UaipError::InternalError("Failed to list tenants".to_string())
        })?
    } else {
        sqlx::query_as::<_, TenantInfo>(
            "SELECT id, slug, name, status, settings, created_at
             FROM tenants
             WHERE id = $1",
        )
        .bind(context.tenant_id)
        .fetch_all(db_pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch tenant {}: {}", context.tenant_id, e);
            UaipError::InternalError("Failed to list tenants".to_string())
        })?
    };

    Ok(Json(TenantListResponse {
        total: tenants.len(),
        tenants,
    }))
}

pub async fn get_tenant(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(tenant_id): Path<Uuid>,
) -> ApiResult<Json<TenantInfo>> {
    if !context.is_admin() && context.tenant_id != tenant_id {
        return Err(
            UaipError::AuthorizationFailed("Cannot access another tenant".to_string()).into(),
        );
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let tenant = sqlx::query_as::<_, TenantInfo>(
        "SELECT id, slug, name, status, settings, created_at
         FROM tenants
         WHERE id = $1",
    )
    .bind(tenant_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to fetch tenant {}: {}", tenant_id, e);
        UaipError::InternalError("Failed to fetch tenant".to_string())
    })?
    .ok_or_else(|| UaipError::NotFound(format!("Tenant '{}' not found", tenant_id)))?;

    Ok(Json(tenant))
}

pub async fn create_tenant(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CreateTenantRequest>,
) -> ApiResult<Json<TenantInfo>> {
    if !context.is_admin() {
        return Err(UaipError::AuthorizationFailed(
            "Only administrators can create tenants".to_string(),
        )
        .into());
    }

    if request.slug.trim().is_empty() {
        return Err(UaipError::InvalidParameter("slug cannot be empty".to_string()).into());
    }
    if request.name.trim().is_empty() {
        return Err(UaipError::InvalidParameter("name cannot be empty".to_string()).into());
    }
    if !request
        .slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(UaipError::InvalidParameter(
            "slug must contain lowercase letters, digits, and '-' only".to_string(),
        )
        .into());
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let tenant = sqlx::query_as::<_, TenantInfo>(
        "INSERT INTO tenants (id, slug, name, status, settings)
         VALUES ($1, $2, $3, 'active', $4)
         RETURNING id, slug, name, status, settings, created_at",
    )
    .bind(Uuid::new_v4())
    .bind(request.slug.trim())
    .bind(request.name.trim())
    .bind(if request.settings.is_null() {
        serde_json::json!({})
    } else {
        request.settings
    })
    .fetch_one(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to create tenant: {}", e);
        UaipError::InternalError("Failed to create tenant".to_string())
    })?;

    Ok(Json(tenant))
}
