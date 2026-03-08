//! Request handlers module

use axum::{http::StatusCode, Extension, Json};
use serde::Serialize;
use std::sync::Arc;

pub mod adapters;
pub mod ai;
pub mod auth;
pub mod automation;
pub mod commands;
pub mod devices;
pub mod discovery;
pub mod media;
pub mod metrics;
pub mod scenarios;
pub mod system;
pub mod tenants;
pub mod users;

use crate::health::{HealthCheckResponse, HealthChecker};

/// Health check handler
pub async fn health_check(
    Extension(checker): Extension<Arc<HealthChecker>>,
) -> Json<HealthCheckResponse> {
    let health = checker.check_health().await;
    Json(health)
}

/// Liveness probe handler
pub async fn health_liveness() -> StatusCode {
    crate::health::liveness_probe().await
}

/// Readiness probe handler
pub async fn health_readiness(Extension(checker): Extension<Arc<HealthChecker>>) -> StatusCode {
    crate::health::readiness_probe(&checker).await
}

#[derive(Debug, Serialize)]
pub struct ProbeStatus {
    pub status: String,
}

/// Liveness probe handler with status body
pub async fn health_liveness_json() -> (StatusCode, Json<ProbeStatus>) {
    (
        StatusCode::OK,
        Json(ProbeStatus {
            status: "alive".to_string(),
        }),
    )
}

/// Readiness probe handler with status body
pub async fn health_readiness_json(
    Extension(checker): Extension<Arc<HealthChecker>>,
) -> (StatusCode, Json<ProbeStatus>) {
    let status = crate::health::readiness_probe(&checker).await;
    let text = if status == StatusCode::OK {
        "ready"
    } else {
        "not_ready"
    };
    (
        status,
        Json(ProbeStatus {
            status: text.to_string(),
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_health_check() {
        let checker = Arc::new(HealthChecker::new());
        let response = health_check(Extension(checker)).await;

        assert!(!response.0.version.is_empty());
        assert!(!response.0.timestamp.is_empty());
        assert_eq!(response.0.dependencies.len(), 3); // PostgreSQL, Redis, NATS
    }
}
