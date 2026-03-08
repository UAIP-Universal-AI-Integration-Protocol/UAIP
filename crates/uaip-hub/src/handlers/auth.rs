//! Authentication handlers with JWT token generation and database validation

use axum::{extract::State, http::HeaderMap, Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use uaip_auth::jwt::JwtManager;
use uaip_core::error::UaipError;
use uuid::Uuid;

use crate::api::rest::{ApiResult, AppState, LoginRequest, LoginResponse, RegisterRequest};
use crate::request_context::{default_tenant_id, extract_tenant_header, extract_tenant_scope};

/// Register handler (Public)
pub async fn register(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<RegisterRequest>,
) -> ApiResult<Json<LoginResponse>> {
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let requested_tenant_id = resolve_requested_tenant_id(
        db_pool,
        request.tenant_id.as_deref(),
        request.tenant_slug.as_deref(),
        Some(&headers),
    )
    .await?;

    // 1. Validate Password Strength (Basic)
    if request.password.len() < 12 {
        return Err(UaipError::InvalidParameter(
            "Password must be at least 12 characters".to_string(),
        )
        .into());
    }

    // 2. Check if user exists
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM users WHERE email = $1 AND tenant_id = $2)",
    )
    .bind(&request.email)
    .bind(requested_tenant_id)
    .fetch_one(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error checking user existence: {}", e);
        UaipError::InternalError("Registration failed".to_string())
    })?;

    if exists {
        return Err(UaipError::InvalidParameter("Email already registered".to_string()).into());
    }

    // 3. Hash Password
    let password_hash = bcrypt::hash(&request.password, bcrypt::DEFAULT_COST)
        .map_err(|_| UaipError::InternalError("Failed to hash password".to_string()))?;

    // 4. Create User
    // Default Role: viewer
    // Active: true
    let user_id = uuid::Uuid::new_v4();
    let default_role = "viewer";
    let default_rbac_role = "monitor";

    // Transaction for user creation + role assignment
    let mut tx = db_pool.begin().await.map_err(|e| {
        tracing::error!("Failed to start transaction: {}", e);
        UaipError::InternalError("Registration failed".to_string())
    })?;

    sqlx::query(
        "INSERT INTO users (id, email, password_hash, name, role, active, require_password_change, tenant_id) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(user_id)
    .bind(&request.email)
    .bind(password_hash)
    .bind(&request.name)
    .bind(default_role)
    .bind(true) // active
    .bind(false) // require_password_change
    .bind(requested_tenant_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!("Failed to create user: {}", e);
        UaipError::InternalError("Registration failed".to_string())
    })?;

    // Assign Role in entity_roles
    let role_id: uuid::Uuid = sqlx::query_scalar("SELECT id FROM roles WHERE name = $1")
        .bind(default_rbac_role)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch default role id: {}", e);
            UaipError::InternalError("Registration failed".to_string())
        })?;

    sqlx::query(
        "INSERT INTO entity_roles (tenant_id, entity_id, entity_type, role_id) VALUES ($1, $2, 'user', $3)",
    )
    .bind(requested_tenant_id)
    .bind(user_id)
    .bind(role_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!("Failed to assign role: {}", e);
        UaipError::InternalError("Registration failed".to_string())
    })?;

    sqlx::query(
        "INSERT INTO tenant_memberships (tenant_id, user_id, role, is_owner)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(requested_tenant_id)
    .bind(user_id)
    .bind(default_role)
    .bind(false)
    .execute(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!("Failed to create tenant membership: {}", e);
        UaipError::InternalError("Registration failed".to_string())
    })?;

    tx.commit().await.map_err(|e| {
        tracing::error!("Failed to commit transaction: {}", e);
        UaipError::InternalError("Registration failed".to_string())
    })?;

    // 5. Auto-Login (Generate Token)
    let scopes = build_scopes_for_user(default_role);

    generate_token_response(
        &user_id.to_string(),
        &request.email,
        &request.name,
        scopes,
        requested_tenant_id,
        false,
        db_pool,
        true,
    )
    .await
}

/// Login handler (OAuth 2.0 client_credentials flow + password flow for humans)
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(request): Json<LoginRequest>,
) -> ApiResult<Json<LoginResponse>> {
    if request.grant_type != "client_credentials" {
        return Err(UaipError::InvalidParameter(
            "grant_type must be 'client_credentials'".to_string(),
        )
        .into());
    }

    // Validate request inputs (basic)
    if request.client_id.is_empty() {
        return Err(UaipError::InvalidParameter("client_id is required".to_string()).into());
    }
    let client_secret = request
        .client_secret
        .as_ref()
        .ok_or_else(|| UaipError::InvalidParameter("client_secret is required".to_string()))?;

    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    let requested_tenant_id =
        resolve_requested_tenant_id(db_pool, request.tenant_id.as_deref(), None, None).await?;

    // Strategy:
    // 1. Try to find in `users` table (Human)
    // 2. If not found, try `ai_agents` table (Machine)

    #[derive(sqlx::FromRow)]
    struct UserRecord {
        id: Uuid,
        email: String,
        password_hash: String,
        name: String,
        role: String,
        active: bool,
        require_password_change: bool,
        tenant_id: Uuid,
    }

    let user = sqlx::query_as::<_, UserRecord>(
        "SELECT id, email, password_hash, name, role, active, require_password_change, tenant_id
         FROM users
         WHERE email = $1 AND tenant_id = $2",
    )
    .bind(&request.client_id)
    .bind(requested_tenant_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error during user authentication: {}", e);
        UaipError::InternalError("Authentication failed".to_string())
    })?;

    if let Some(user) = user {
        if !user.active {
            return Err(UaipError::AuthenticationFailed("Account is inactive".to_string()).into());
        }

        let password_valid = bcrypt::verify(client_secret, &user.password_hash).map_err(|e| {
            tracing::error!("Password verification error: {}", e);
            UaipError::InternalError("Authentication failed".to_string())
        })?;

        if !password_valid {
            return Err(UaipError::AuthenticationFailed("Invalid credentials".to_string()).into());
        }

        let membership_role: Option<String> = sqlx::query_scalar(
            "SELECT role FROM tenant_memberships WHERE tenant_id = $1 AND user_id = $2",
        )
        .bind(user.tenant_id)
        .bind(user.id)
        .fetch_optional(db_pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to validate tenant membership: {}", e);
            UaipError::InternalError("Authentication failed".to_string())
        })?;

        if membership_role.is_none() {
            return Err(UaipError::AuthenticationFailed(
                "User is not a member of requested tenant".to_string(),
            )
            .into());
        }

        let scopes = build_scopes_for_user(membership_role.as_deref().unwrap_or(&user.role));

        return generate_token_response(
            &user.id.to_string(),
            &user.email,
            &user.name,
            scopes,
            user.tenant_id,
            user.require_password_change,
            db_pool,
            true,
        )
        .await;
    }

    #[derive(Debug, sqlx::FromRow)]
    struct AiAgent {
        id: Uuid,
        client_id: String,
        name: String,
        client_secret_hash: String,
        scopes: Vec<String>,
        active: bool,
        tenant_id: Uuid,
    }

    let agent = sqlx::query_as::<_, AiAgent>(
        "SELECT id, client_id, name, client_secret_hash, scopes, active, tenant_id
         FROM ai_agents
         WHERE client_id = $1 AND tenant_id = $2",
    )
    .bind(&request.client_id)
    .bind(requested_tenant_id)
    .fetch_optional(db_pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error during agent authentication: {}", e);
        UaipError::InternalError("Authentication failed".to_string())
    })?
    .ok_or_else(|| {
        tracing::warn!(
            "Authentication failed for client_id={} tenant={}",
            request.client_id,
            requested_tenant_id
        );
        UaipError::AuthenticationFailed("Invalid credentials".to_string())
    })?;

    if !agent.active {
        return Err(UaipError::AuthenticationFailed("Agent is inactive".to_string()).into());
    }

    let password_valid = bcrypt::verify(client_secret, &agent.client_secret_hash)
        .map_err(|_| UaipError::InternalError("Authentication failed".to_string()))?;

    if !password_valid {
        return Err(UaipError::AuthenticationFailed("Invalid credentials".to_string()).into());
    }

    let scopes = request
        .scope
        .as_ref()
        .map(|s| s.split_whitespace().map(String::from).collect())
        .unwrap_or_else(|| agent.scopes.clone());

    generate_token_response(
        &agent.id.to_string(),
        &agent.client_id,
        &agent.name,
        scopes,
        agent.tenant_id,
        false,
        db_pool,
        false,
    )
    .await
}

/// Refresh request payload
#[derive(Debug, Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
pub struct LogoutResponse {
    pub success: bool,
    pub message: String,
}

/// Refresh access token using an existing refresh token
pub async fn refresh_token(
    State(state): State<Arc<AppState>>,
    Json(request): Json<RefreshTokenRequest>,
) -> ApiResult<Json<LoginResponse>> {
    if request.refresh_token.trim().is_empty() {
        return Err(UaipError::InvalidParameter("refresh_token is required".to_string()).into());
    }

    let jwt_secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "uaip-development-secret-change-in-production".to_string());

    let refresh_jwt_manager = JwtManager::new(
        &jwt_secret,
        "uaip-hub".to_string(),
        "uaip-api".to_string(),
        604800,
    );
    let claims = refresh_jwt_manager
        .validate_token(&request.refresh_token)
        .map_err(|_| {
            UaipError::AuthenticationFailed("Invalid or expired refresh token".to_string())
        })?;
    let token_tenant_id = extract_tenant_scope(&claims.scopes).unwrap_or_else(default_tenant_id);

    let mut require_password_change = false;
    if let Some(db_pool) = state.db_pool.as_ref() {
        let entity_id = Uuid::parse_str(&claims.sub).map_err(|_| {
            UaipError::AuthenticationFailed("Invalid subject in refresh token".to_string())
        })?;

        let user_record: Option<(bool, bool)> = sqlx::query_as(
            "SELECT active, require_password_change FROM users WHERE id = $1 AND tenant_id = $2",
        )
        .bind(entity_id)
        .bind(token_tenant_id)
        .fetch_optional(db_pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to query user for refresh token: {}", e);
            UaipError::InternalError("Failed to validate refresh token".to_string())
        })?;

        if let Some((active, require_change)) = user_record {
            if !active {
                return Err(
                    UaipError::AuthenticationFailed("Account is inactive".to_string()).into(),
                );
            }
            require_password_change = require_change;
            sqlx::query("UPDATE users SET last_login = NOW() WHERE id = $1 AND tenant_id = $2")
                .bind(entity_id)
                .bind(token_tenant_id)
                .execute(db_pool)
                .await
                .ok();
        } else {
            let agent_active: Option<bool> =
                sqlx::query_scalar("SELECT active FROM ai_agents WHERE id = $1 AND tenant_id = $2")
                    .bind(entity_id)
                    .bind(token_tenant_id)
                    .fetch_optional(db_pool)
                    .await
                    .map_err(|e| {
                        tracing::error!("Failed to query agent for refresh token: {}", e);
                        UaipError::InternalError("Failed to validate refresh token".to_string())
                    })?;

            match agent_active {
                Some(true) => {
                    sqlx::query(
                        "UPDATE ai_agents SET last_authenticated = NOW() WHERE id = $1 AND tenant_id = $2",
                    )
                        .bind(entity_id)
                        .bind(token_tenant_id)
                        .execute(db_pool)
                        .await
                        .ok();
                }
                Some(false) => {
                    return Err(
                        UaipError::AuthenticationFailed("Agent is inactive".to_string()).into(),
                    );
                }
                None => {
                    return Err(
                        UaipError::AuthenticationFailed("Unknown subject".to_string()).into(),
                    );
                }
            }
        }
    }

    let access_manager = JwtManager::new(
        &jwt_secret,
        "uaip-hub".to_string(),
        "uaip-api".to_string(),
        3600,
    );
    let access_token = access_manager
        .generate_token(
            &claims.sub,
            &claims.client_id,
            claims.scopes.clone(),
            claims.session_id.clone(),
        )
        .map_err(|e| {
            tracing::error!("Failed to generate access token on refresh: {}", e);
            UaipError::InternalError("Failed to refresh token".to_string())
        })?;

    let new_refresh_token = refresh_jwt_manager
        .generate_token(
            &claims.sub,
            &claims.client_id,
            claims.scopes.clone(),
            claims.session_id,
        )
        .map_err(|e| {
            tracing::error!("Failed to rotate refresh token: {}", e);
            UaipError::InternalError("Failed to refresh token".to_string())
        })?;

    Ok(Json(LoginResponse {
        access_token,
        token_type: "Bearer".to_string(),
        expires_in: 3600,
        scope: Some(claims.scopes.join(" ")),
        tenant_id: Some(token_tenant_id.to_string()),
        refresh_token: Some(new_refresh_token),
        require_password_change,
    }))
}

/// Logout handler.
///
/// JWTs are stateless; current implementation records an audit event and returns success.
pub async fn logout(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<LogoutResponse>> {
    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .unwrap_or_default();

    if !auth_header.starts_with("Bearer ") {
        return Ok(Json(LogoutResponse {
            success: true,
            message: "Logged out".to_string(),
        }));
    }

    let token = &auth_header[7..];
    let jwt_secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "uaip-development-secret-change-in-production".to_string());
    let jwt_manager = JwtManager::new(
        &jwt_secret,
        "uaip-hub".to_string(),
        "uaip-api".to_string(),
        3600,
    );

    if let Ok(claims) = jwt_manager.validate_token(token) {
        if let Some(db_pool) = state.db_pool.as_ref() {
            let tenant_id = extract_tenant_scope(&claims.scopes).unwrap_or_else(default_tenant_id);
            log_audit_event(
                db_pool,
                tenant_id,
                &claims.sub,
                "unknown",
                "logout",
                true,
                None,
            )
            .await;
        }
    }

    Ok(Json(LogoutResponse {
        success: true,
        message: "Logged out".to_string(),
    }))
}

// Helper to generate token response (avoids duplication)
async fn generate_token_response(
    id: &str,
    client_id: &str,
    _name: &str, // unused for now but good to pass
    mut scopes: Vec<String>,
    tenant_id: Uuid,
    require_password_change: bool,
    db_pool: &sqlx::PgPool,
    is_user: bool,
) -> ApiResult<Json<LoginResponse>> {
    push_unique_scope(&mut scopes, format!("tenant:{}", tenant_id));
    push_unique_scope(
        &mut scopes,
        format!("entity:{}", if is_user { "user" } else { "ai_agent" }),
    );

    let jwt_secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "uaip-development-secret-change-in-production".to_string());

    let jwt_manager = JwtManager::new(
        &jwt_secret,
        "uaip-hub".to_string(),
        "uaip-api".to_string(),
        3600,
    );
    let access_token = jwt_manager
        .generate_token(id, client_id, scopes.clone(), None)
        .map_err(|e| {
            tracing::error!("Failed to generate token: {}", e);
            UaipError::InternalError("Failed to generate token".to_string())
        })?;

    let refresh_jwt_manager = JwtManager::new(
        &jwt_secret,
        "uaip-hub".to_string(),
        "uaip-api".to_string(),
        604800,
    );
    let refresh_token = refresh_jwt_manager
        .generate_token(id, client_id, scopes.clone(), None)
        .map_err(|e| {
            tracing::error!("Failed to generate refresh token: {}", e);
            UaipError::InternalError("Failed to generate refresh token".to_string())
        })?;

    // Update last_authenticated
    let update_query = if is_user {
        "UPDATE users SET last_login = NOW() WHERE id = $1"
    } else {
        "UPDATE ai_agents SET last_authenticated = NOW() WHERE id = $1"
    };

    if let Ok(uuid_id) = uuid::Uuid::parse_str(id) {
        sqlx::query(update_query)
            .bind(uuid_id)
            .execute(db_pool)
            .await
            .ok();
    } else {
        tracing::warn!(
            "Unable to parse token subject '{}' as UUID for login timestamp update",
            id
        );
    }

    // Log success
    log_audit_event(
        db_pool,
        tenant_id,
        id,
        if is_user { "user" } else { "ai_agent" },
        "login",
        true,
        None,
    )
    .await;

    Ok(Json(LoginResponse {
        access_token,
        token_type: "Bearer".to_string(),
        expires_in: 3600,
        scope: Some(scopes.join(" ")),
        tenant_id: Some(tenant_id.to_string()),
        refresh_token: Some(refresh_token),
        require_password_change,
    }))
}

fn build_scopes_for_user(role: &str) -> Vec<String> {
    match role {
        "admin" => vec![
            "admin".to_string(),
            "tenant:admin".to_string(),
            "user:manage".to_string(),
            "adapter:read".to_string(),
            "adapter:write".to_string(),
            "adapter:execute".to_string(),
            "device:read".to_string(),
            "device:write".to_string(),
            "device:execute".to_string(),
            "device:delete".to_string(),
            "telemetry:read".to_string(),
            "automation:read".to_string(),
            "automation:write".to_string(),
            "ai:read".to_string(),
            "ai:write".to_string(),
        ],
        "operator" => vec![
            "adapter:read".to_string(),
            "adapter:write".to_string(),
            "adapter:execute".to_string(),
            "device:read".to_string(),
            "device:write".to_string(),
            "device:execute".to_string(),
            "telemetry:read".to_string(),
            "automation:read".to_string(),
            "automation:write".to_string(),
            "ai:read".to_string(),
        ],
        _ => vec![
            "adapter:read".to_string(),
            "device:read".to_string(),
            "telemetry:read".to_string(),
            "automation:read".to_string(),
            "ai:read".to_string(),
        ],
    }
}

fn push_unique_scope(scopes: &mut Vec<String>, scope: String) {
    if !scopes.iter().any(|existing| existing == &scope) {
        scopes.push(scope);
    }
}

async fn resolve_requested_tenant_id(
    db_pool: &sqlx::PgPool,
    tenant_id_from_payload: Option<&str>,
    tenant_slug_from_payload: Option<&str>,
    headers: Option<&HeaderMap>,
) -> Result<Uuid, UaipError> {
    let tenant_from_payload = tenant_id_from_payload
        .map(|value| {
            Uuid::parse_str(value)
                .map_err(|_| UaipError::InvalidParameter("Invalid tenant_id".to_string()))
        })
        .transpose()?;

    let tenant_from_slug = if let Some(slug) = tenant_slug_from_payload {
        Some(
            sqlx::query_scalar::<_, Uuid>("SELECT id FROM tenants WHERE slug = $1")
                .bind(slug)
                .fetch_optional(db_pool)
                .await
                .map_err(|e| {
                    tracing::error!("Failed to resolve tenant slug '{}': {}", slug, e);
                    UaipError::InternalError("Failed to resolve tenant".to_string())
                })?
                .ok_or_else(|| UaipError::NotFound(format!("Tenant slug '{}' not found", slug)))?,
        )
    } else {
        None
    };

    let tenant_from_header = headers.and_then(extract_tenant_header);

    let chosen = tenant_from_payload
        .or(tenant_from_slug)
        .or(tenant_from_header)
        .unwrap_or_else(default_tenant_id);

    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM tenants WHERE id = $1)")
        .bind(chosen)
        .fetch_one(db_pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to validate tenant {}: {}", chosen, e);
            UaipError::InternalError("Failed to resolve tenant".to_string())
        })?;

    if !exists {
        return Err(UaipError::NotFound(format!(
            "Tenant '{}' not found",
            chosen
        )));
    }

    Ok(chosen)
}

/// Change password request
#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

/// Change password handler
pub async fn change_password(
    State(state): State<Arc<AppState>>,
    // We need to extract the user ID from the JWT token (middleware usually handles this,
    // but here we might need to extract it manually or rely on a "claims" extractor if implemented.
    // For now, let's assume we pass the token in header and validate it manually, or use an extension).
    // ACTUALLY: The router setup in rest.rs doesn't show auth middleware yet for protected routes.
    // We should probably rely on the Authorization header.
    // Let's keep it simple: Extracts Bearer token, validates it, gets user ID.
    headers: axum::http::HeaderMap,
    Json(request): Json<ChangePasswordRequest>,
) -> ApiResult<Json<bool>> {
    // 1. Extract and validate token
    let auth_header = headers
        .get("Authorization")
        .ok_or_else(|| UaipError::AuthenticationFailed("Missing Authorization header".to_string()))?
        .to_str()
        .map_err(|_| UaipError::AuthenticationFailed("Invalid Authorization header".to_string()))?;

    if !auth_header.starts_with("Bearer ") {
        return Err(UaipError::AuthenticationFailed("Invalid token type".to_string()).into());
    }

    let token = &auth_header[7..];

    // JWT validation requires secrets, etc. Reuse JwtManager logic?
    // We need a way to validate token easily.
    let jwt_secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "uaip-development-secret-change-in-production".to_string());

    let jwt_manager = JwtManager::new(
        &jwt_secret,
        "uaip-hub".to_string(),
        "uaip-api".to_string(),
        3600,
    );

    let claims = jwt_manager
        .validate_token(token)
        .map_err(|_| UaipError::AuthenticationFailed("Invalid or expired token".to_string()))?;
    let token_tenant_id = extract_tenant_scope(&claims.scopes).unwrap_or_else(default_tenant_id);

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| UaipError::AuthenticationFailed("Invalid user ID in token".to_string()))?;

    // 2. Database interaction
    let db_pool = state
        .db_pool
        .as_ref()
        .ok_or_else(|| UaipError::InternalError("Database not configured".to_string()))?;

    // 3. Verify current password
    // 3. Verify current password and update
    // Try Users table first
    let user_check: Option<(String,)> =
        sqlx::query_as("SELECT password_hash FROM users WHERE id = $1 AND tenant_id = $2")
            .bind(user_id)
            .bind(token_tenant_id)
            .fetch_optional(db_pool)
            .await
            .unwrap_or(None); // Ignore error for check

    let (table_name, password_column, pk_column, require_change_update) =
        if let Some(current_hash) = user_check {
            let password_valid =
                bcrypt::verify(&request.current_password, &current_hash.0).unwrap_or(false);
            if !password_valid {
                return Err(UaipError::AuthenticationFailed(
                    "Invalid current password".to_string(),
                )
                .into());
            }
            (
                "users",
                "password_hash",
                "id",
                ", require_password_change = FALSE",
            )
        } else {
            // Try AI Agents table
            let agent_check: Option<(String,)> = sqlx::query_as(
                "SELECT client_secret_hash FROM ai_agents WHERE id = $1 AND tenant_id = $2",
            )
            .bind(user_id)
            .bind(token_tenant_id)
            .fetch_optional(db_pool)
            .await
            .unwrap_or(None);

            if let Some(current_hash) = agent_check {
                let password_valid =
                    bcrypt::verify(&request.current_password, &current_hash.0).unwrap_or(false);
                if !password_valid {
                    return Err(UaipError::AuthenticationFailed(
                        "Invalid current password".to_string(),
                    )
                    .into());
                }
                ("ai_agents", "client_secret_hash", "id", "") // No require_password_change column for agents
            } else {
                return Err(UaipError::AuthenticationFailed("User not found".to_string()).into());
            }
        };

    // 4. Update with new password
    if request.new_password.len() < 8 {
        return Err(UaipError::InvalidParameter(
            "Password must be at least 8 characters".to_string(),
        )
        .into());
    }

    let new_hash = bcrypt::hash(&request.new_password, bcrypt::DEFAULT_COST)
        .map_err(|_| UaipError::InternalError("Failed to hash password".to_string()))?;

    // Construct query dynamically (safe table names from literals above)
    let query = format!(
        "UPDATE {} SET {} = $1{} WHERE {} = $2 AND tenant_id = $3",
        table_name, password_column, require_change_update, pk_column
    );

    sqlx::query(&query)
        .bind(new_hash)
        .bind(user_id)
        .bind(token_tenant_id)
        .execute(db_pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to update password: {}", e);
            UaipError::InternalError("Failed to update password".to_string())
        })?;

    Ok(Json(true))
}

/// Log an audit event
async fn log_audit_event(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    entity_id: &str,
    entity_type: &str,
    action: &str,
    success: bool,
    error_message: Option<&str>,
) {
    let entity_uuid = Uuid::parse_str(entity_id).ok();

    sqlx::query(
        "INSERT INTO audit_log (tenant_id, entity_id, entity_type, action, success, error_message, metadata)
         VALUES ($1, $2, $3, $4, $5, $6, '{}')",
    )
    .bind(tenant_id)
    .bind(entity_uuid)
    .bind(entity_type)
    .bind(action)
    .bind(success)
    .bind(error_message)
    .execute(pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to log audit event: {}", e);
    })
    .ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_login_invalid_grant_type() {
        let state = Arc::new(AppState::new());
        let request = LoginRequest {
            grant_type: "password".to_string(),
            client_id: "test_client".to_string(),
            client_secret: Some("test_secret".to_string()),
            scope: None,
            tenant_id: None,
        };

        let result = login(State(state), Json(request)).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_login_missing_client_id() {
        let state = Arc::new(AppState::new());
        let request = LoginRequest {
            grant_type: "client_credentials".to_string(),
            client_id: "".to_string(),
            client_secret: Some("test_secret".to_string()),
            scope: None,
            tenant_id: None,
        };

        let result = login(State(state), Json(request)).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_login_missing_client_secret() {
        let state = Arc::new(AppState::new());
        let request = LoginRequest {
            grant_type: "client_credentials".to_string(),
            client_id: "test_client".to_string(),
            client_secret: None,
            scope: None,
            tenant_id: None,
        };

        let result = login(State(state), Json(request)).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_login_no_database() {
        let state = Arc::new(AppState::new());
        let request = LoginRequest {
            grant_type: "client_credentials".to_string(),
            client_id: "test_client".to_string(),
            client_secret: Some("test_secret".to_string()),
            scope: Some("device:read".to_string()),
            tenant_id: None,
        };

        let result = login(State(state), Json(request)).await;
        assert!(result.is_err());
        // Should fail with "Database not configured"
    }

    #[tokio::test]
    async fn test_logout_without_authorization_header() {
        let state = Arc::new(AppState::new());
        let headers = HeaderMap::new();

        let response = logout(State(state), headers)
            .await
            .expect("logout should not fail");
        assert!(response.0.success);
    }
}
