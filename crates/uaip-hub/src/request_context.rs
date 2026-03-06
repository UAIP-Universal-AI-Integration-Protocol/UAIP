//! Request context extracted from JWT claims.
//!
//! Carries tenant scope and permissions for handler-level authorization checks.

use axum::http::HeaderMap;
use uaip_auth::jwt::Claims;
use uaip_core::error::UaipError;
use uuid::Uuid;

pub const DEFAULT_TENANT_ID: &str = "00000000-0000-0000-0000-000000000001";
const TENANT_SCOPE_PREFIX: &str = "tenant:";
const ENTITY_SCOPE_PREFIX: &str = "entity:";

#[derive(Debug, Clone)]
pub struct RequestContext {
    pub subject_id: String,
    pub client_id: String,
    pub entity_type: String,
    pub tenant_id: Uuid,
    pub scopes: Vec<String>,
}

impl RequestContext {
    pub fn from_claims(claims: Claims, headers: Option<&HeaderMap>) -> Result<Self, UaipError> {
        let scope_tenant_id = extract_tenant_scope(&claims.scopes);
        let header_tenant_id = headers.and_then(extract_tenant_header);

        let tenant_id = match (header_tenant_id, scope_tenant_id) {
            (Some(header), Some(scope)) if header == scope => header,
            (Some(_), Some(_)) => {
                return Err(UaipError::AuthorizationFailed(
                    "Requested tenant does not match token tenant".to_string(),
                ))
            }
            (Some(header), None) => header,
            (None, Some(scope)) => scope,
            (None, None) => default_tenant_id(),
        };

        let entity_type = claims
            .scopes
            .iter()
            .find_map(|scope| scope.strip_prefix(ENTITY_SCOPE_PREFIX))
            .unwrap_or("unknown")
            .to_string();

        Ok(Self {
            subject_id: claims.sub,
            client_id: claims.client_id,
            entity_type,
            tenant_id,
            scopes: claims.scopes,
        })
    }

    pub fn is_admin(&self) -> bool {
        self.scopes.iter().any(|scope| {
            matches!(
                scope.as_str(),
                "admin" | "*:*" | "system:configure" | "tenant:admin"
            )
        })
    }

    pub fn has_scope(&self, resource: &str, action: &str) -> bool {
        if self.is_admin() {
            return true;
        }

        let exact = format!("{resource}:{action}");
        let resource_wildcard = format!("{resource}:*");
        let action_wildcard = format!("*:{action}");

        self.scopes.iter().any(|scope| {
            scope == &exact || scope == &resource_wildcard || scope == &action_wildcard
        })
    }

    pub fn require_scope(&self, resource: &str, action: &str) -> Result<(), UaipError> {
        if self.has_scope(resource, action) {
            return Ok(());
        }

        Err(UaipError::AuthorizationFailed(format!(
            "Missing required scope '{resource}:{action}'"
        )))
    }
}

pub fn default_tenant_id() -> Uuid {
    std::env::var("DEFAULT_TENANT_ID")
        .ok()
        .and_then(|value| Uuid::parse_str(&value).ok())
        .unwrap_or_else(|| Uuid::parse_str(DEFAULT_TENANT_ID).expect("valid default tenant id"))
}

pub fn extract_tenant_scope(scopes: &[String]) -> Option<Uuid> {
    scopes
        .iter()
        .find_map(|scope| scope.strip_prefix(TENANT_SCOPE_PREFIX))
        .and_then(|value| Uuid::parse_str(value).ok())
}

pub fn extract_tenant_header(headers: &HeaderMap) -> Option<Uuid> {
    let raw = headers
        .get("x-tenant-id")
        .or_else(|| headers.get("X-Tenant-Id"))
        .or_else(|| headers.get("X-Tenant-ID"))?
        .to_str()
        .ok()?;

    Uuid::parse_str(raw).ok()
}
