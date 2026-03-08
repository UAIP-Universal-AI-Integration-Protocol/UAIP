//! Authentication middleware for protected REST endpoints.

use axum::{
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use uaip_auth::jwt::{Claims, JwtManager};
use uaip_core::error::{ErrorCode, ErrorResponse};

use crate::request_context::RequestContext;

/// Validate Bearer JWT for protected routes.
pub async fn auth_middleware(mut request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();

    // Browser CORS preflight requests must pass through untouched so CorsLayer
    // can emit the required Access-Control-* headers.
    if method == Method::OPTIONS {
        return next.run(request).await;
    }

    if is_public_route(&method, &path) {
        return next.run(request).await;
    }

    let token = match extract_bearer_token(&request) {
        Some(token) => token,
        None => return unauthorized("Missing or invalid Authorization header"),
    };

    let jwt_secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "uaip-development-secret-change-in-production".to_string());
    let jwt_manager = JwtManager::new(
        &jwt_secret,
        "uaip-hub".to_string(),
        "uaip-api".to_string(),
        3600,
    );

    let claims = match jwt_manager.validate_token(token) {
        Ok(claims) => claims,
        Err(_) => return unauthorized("Invalid or expired token"),
    };

    let context = match RequestContext::from_claims(claims.clone(), Some(request.headers())) {
        Ok(context) => context,
        Err(_) => return unauthorized("Invalid tenant context"),
    };

    request.extensions_mut().insert::<Claims>(claims);
    request.extensions_mut().insert::<RequestContext>(context);
    next.run(request).await
}

fn extract_bearer_token(request: &Request) -> Option<&str> {
    let header = request
        .headers()
        .get("Authorization")
        .or_else(|| request.headers().get("authorization"))?
        .to_str()
        .ok()?;

    header.strip_prefix("Bearer ")
}

fn is_public_route(method: &Method, path: &str) -> bool {
    if path.starts_with("/api/v1/auth/") {
        return true;
    }

    if path == "/metrics"
        || path == "/api/v1/system/metrics"
        || path == "/api/v1/system/status"
        || path == "/api/v1/system/health"
        || path.starts_with("/api/v1/system/health/")
        || path == "/ws"
        || path == "/ws/devices"
    {
        return true;
    }

    if path == "/api/v1/devices/register" || path == "/api/v1/devices/register/complete" {
        return true;
    }

    // Devices may push telemetry without bearer token in constrained environments.
    *method == Method::POST && path.ends_with("/telemetry")
}

fn unauthorized(message: &str) -> Response {
    let error = ErrorResponse::new(ErrorCode::AuthenticationFailed, message.to_string());
    (StatusCode::UNAUTHORIZED, Json(error)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_public_routes() {
        assert!(is_public_route(&Method::GET, "/api/v1/system/health"));
        assert!(is_public_route(&Method::POST, "/api/v1/auth/login"));
        assert!(is_public_route(
            &Method::POST,
            "/api/v1/devices/device-1/telemetry"
        ));
        assert!(!is_public_route(&Method::GET, "/api/v1/devices"));
    }
}
