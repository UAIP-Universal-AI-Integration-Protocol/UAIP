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

#[derive(Debug, Deserialize)]
pub struct UpdateTenantRequest {
    pub slug: Option<String>,
    pub name: Option<String>,
    pub settings: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct TenantStatusRequest {
    pub status: String,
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

fn require_tenant_read(context: &RequestContext) -> Result<(), UaipError> {
    context.require_scope("tenant", "read")
}

fn require_tenant_write(context: &RequestContext) -> Result<(), UaipError> {
    context.require_scope("tenant", "write")
}

fn normalize_slug(slug: &str) -> Result<String, UaipError> {
    let slug = slug.trim();
    if slug.is_empty() {
        return Err(UaipError::InvalidParameter(
            "slug cannot be empty".to_string(),
        ));
    }

    if !slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(UaipError::InvalidParameter(
            "slug must contain lowercase letters, digits, and '-' only".to_string(),
        ));
    }

    Ok(slug.to_string())
}

fn normalize_name(name: &str) -> Result<String, UaipError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(UaipError::InvalidParameter(
            "name cannot be empty".to_string(),
        ));
    }

    Ok(name.to_string())
}

fn normalize_status(status: &str) -> Result<String, UaipError> {
    let status = status.trim();
    match status {
        "active" | "suspended" | "archived" => Ok(status.to_string()),
        _ => Err(UaipError::InvalidParameter(
            "status must be one of: active, suspended, archived".to_string(),
        )),
    }
}

fn map_tenant_write_error(error: sqlx::Error, action: &str) -> UaipError {
    if let sqlx::Error::Database(db_error) = &error {
        if db_error.code().as_deref() == Some("23505") {
            return UaipError::InvalidParameter("tenant slug already exists".to_string());
        }
    }

    tracing::error!("Failed to {} tenant: {}", action, error);
    UaipError::InternalError(format!("Failed to {} tenant", action))
}

async fn fetch_tenant_by_id(
    db_pool: &sqlx::PgPool,
    tenant_id: Uuid,
) -> Result<TenantInfo, UaipError> {
    sqlx::query_as::<_, TenantInfo>(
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
    .ok_or_else(|| UaipError::NotFound(format!("Tenant '{}' not found", tenant_id)))
}

pub async fn list_tenants(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
) -> ApiResult<Json<TenantListResponse>> {
    require_tenant_read(&context)?;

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
    require_tenant_read(&context)?;

    if !context.is_admin() && context.tenant_id != tenant_id {
        return Err(
            UaipError::AuthorizationFailed("Cannot access another tenant".to_string()).into(),
        );
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    Ok(Json(fetch_tenant_by_id(db_pool, tenant_id).await?))
}

pub async fn create_tenant(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Json(request): Json<CreateTenantRequest>,
) -> ApiResult<Json<TenantInfo>> {
    require_tenant_write(&context)?;

    if !context.is_admin() {
        return Err(UaipError::AuthorizationFailed(
            "Only administrators can create tenants".to_string(),
        )
        .into());
    }

    let slug = normalize_slug(&request.slug)?;
    let name = normalize_name(&request.name)?;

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
    .bind(slug)
    .bind(name)
    .bind(if request.settings.is_null() {
        serde_json::json!({})
    } else {
        request.settings
    })
    .fetch_one(db_pool)
    .await
    .map_err(|e| map_tenant_write_error(e, "create"))?;

    Ok(Json(tenant))
}

pub async fn update_tenant(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<UpdateTenantRequest>,
) -> ApiResult<Json<TenantInfo>> {
    require_tenant_write(&context)?;

    if !context.is_admin() && context.tenant_id != tenant_id {
        return Err(
            UaipError::AuthorizationFailed("Cannot update another tenant".to_string()).into(),
        );
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let existing = fetch_tenant_by_id(db_pool, tenant_id).await?;
    let slug = match request.slug {
        Some(slug) => normalize_slug(&slug)?,
        None => existing.slug,
    };
    let name = match request.name {
        Some(name) => normalize_name(&name)?,
        None => existing.name,
    };
    let settings = request.settings.unwrap_or(existing.settings);

    let tenant = sqlx::query_as::<_, TenantInfo>(
        "UPDATE tenants
         SET slug = $1, name = $2, settings = $3, updated_at = NOW()
         WHERE id = $4
         RETURNING id, slug, name, status, settings, created_at",
    )
    .bind(slug)
    .bind(name)
    .bind(settings)
    .bind(tenant_id)
    .fetch_one(db_pool)
    .await
    .map_err(|e| map_tenant_write_error(e, "update"))?;

    Ok(Json(tenant))
}

pub async fn set_tenant_status(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<RequestContext>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<TenantStatusRequest>,
) -> ApiResult<Json<TenantInfo>> {
    require_tenant_write(&context)?;

    if !context.is_admin() {
        return Err(UaipError::AuthorizationFailed(
            "Only administrators can change tenant status".to_string(),
        )
        .into());
    }

    let status = normalize_status(&request.status)?;
    if tenant_id == crate::request_context::default_tenant_id() && status != "active" {
        return Err(UaipError::NotPermitted(
            "Default tenant cannot be suspended or archived".to_string(),
        )
        .into());
    }

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let tenant = sqlx::query_as::<_, TenantInfo>(
        "UPDATE tenants
         SET status = $1, updated_at = NOW()
         WHERE id = $2
         RETURNING id, slug, name, status, settings, created_at",
    )
    .bind(status)
    .bind(tenant_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| map_tenant_write_error(e, "update"))?
    .ok_or_else(|| UaipError::NotFound(format!("Tenant '{}' not found", tenant_id)))?;

    Ok(Json(tenant))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context_with_scopes(scopes: &[&str], tenant_id: Uuid) -> Extension<RequestContext> {
        Extension(RequestContext {
            subject_id: "test-user".to_string(),
            client_id: "test-client".to_string(),
            entity_type: "user".to_string(),
            tenant_id,
            scopes: scopes.iter().map(|scope| (*scope).to_string()).collect(),
        })
    }

    #[test]
    fn test_normalize_slug_rejects_invalid_values() {
        assert!(normalize_slug("").is_err());
        assert!(normalize_slug("Tenant").is_err());
        assert!(normalize_slug("tenant_name").is_err());
        assert_eq!(
            normalize_slug("tenant-01").expect("valid slug"),
            "tenant-01"
        );
    }

    #[test]
    fn test_normalize_status_accepts_known_values() {
        assert_eq!(
            normalize_status("active").expect("active should be valid"),
            "active"
        );
        assert_eq!(
            normalize_status("suspended").expect("suspended should be valid"),
            "suspended"
        );
        assert!(normalize_status("disabled").is_err());
    }

    #[tokio::test]
    async fn test_list_tenants_requires_scope() {
        let state = Arc::new(AppState::new());
        let tenant_id = Uuid::new_v4();

        let result = list_tenants(
            State(state),
            context_with_scopes(&["device:read"], tenant_id),
        )
        .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_update_tenant_rejects_cross_tenant_access() {
        let state = Arc::new(AppState::new());
        let context = context_with_scopes(&["tenant:write"], Uuid::new_v4());

        let result = update_tenant(
            State(state),
            context,
            Path(Uuid::new_v4()),
            Json(UpdateTenantRequest {
                slug: Some("tenant-two".to_string()),
                name: Some("Tenant Two".to_string()),
                settings: None,
            }),
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_set_tenant_status_requires_admin() {
        let state = Arc::new(AppState::new());
        let tenant_id = Uuid::new_v4();

        let result = set_tenant_status(
            State(state),
            context_with_scopes(&["tenant:write"], tenant_id),
            Path(tenant_id),
            Json(TenantStatusRequest {
                status: "suspended".to_string(),
            }),
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_set_tenant_status_protects_default_tenant() {
        let state = Arc::new(AppState::new());
        let tenant_id = crate::request_context::default_tenant_id();

        let result = set_tenant_status(
            State(state),
            context_with_scopes(&["tenant:write", "tenant:admin"], tenant_id),
            Path(tenant_id),
            Json(TenantStatusRequest {
                status: "archived".to_string(),
            }),
        )
        .await;

        assert!(result.is_err());
    }
}
