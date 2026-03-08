//! REST API endpoints

use axum::{
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use uaip_core::error::{ErrorResponse, UaipError};

/// Result type for API handlers
pub type ApiResult<T> = Result<T, ApiError>;

use crate::api::websocket;
use crate::handlers;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub db_pool: Option<sqlx::PgPool>,
    pub redis_client: Option<redis::Client>,
    pub nats_client: Option<async_nats::Client>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            db_pool: None,
            redis_client: None,
            nats_client: None,
        }
    }

    pub fn with_db(mut self, pool: sqlx::PgPool) -> Self {
        self.db_pool = Some(pool);
        self
    }

    pub fn with_redis(mut self, client: redis::Client) -> Self {
        self.redis_client = Some(client);
        self
    }

    pub fn with_nats(mut self, client: async_nats::Client) -> Self {
        self.nats_client = Some(client);
        self
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// Create the REST API router
pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        // Health check
        .route("/api/v1/system/health", get(handlers::health_check))
        .route("/api/v1/system/status", get(handlers::health_check))
        .route(
            "/api/v1/system/backup",
            post(handlers::system::create_system_backup),
        )
        .route(
            "/api/v1/system/health/liveness",
            get(handlers::health_liveness_json),
        )
        .route(
            "/api/v1/system/health/readiness",
            get(handlers::health_readiness_json),
        )
        // Metrics endpoint for Prometheus
        .route("/metrics", get(handlers::metrics::metrics_handler))
        .route(
            "/api/v1/system/metrics",
            get(handlers::metrics::metrics_handler),
        )
        // Authentication
        .route("/api/v1/auth/login", post(handlers::auth::login))
        .route("/api/v1/auth/refresh", post(handlers::auth::refresh_token))
        .route("/api/v1/auth/logout", post(handlers::auth::logout))
        .route("/api/v1/auth/register", post(handlers::auth::register))
        .route(
            "/api/v1/auth/change-password",
            post(handlers::auth::change_password),
        )
        // Tenant Management
        .route("/api/v1/tenants", get(handlers::tenants::list_tenants))
        .route("/api/v1/tenants", post(handlers::tenants::create_tenant))
        .route("/api/v1/tenants/:id", get(handlers::tenants::get_tenant))
        .route("/api/v1/tenants/:id", put(handlers::tenants::update_tenant))
        .route(
            "/api/v1/tenants/:id/status",
            post(handlers::tenants::set_tenant_status),
        )
        // User Management
        .route("/api/v1/users", get(handlers::users::list_users))
        .route("/api/v1/users/register", post(handlers::users::create_user))
        .route("/api/v1/users/:id", delete(handlers::users::delete_user))
        .route(
            "/api/v1/users/:id",
            axum::routing::put(handlers::users::update_user),
        )
        .route(
            "/api/v1/users/:id/password",
            axum::routing::put(handlers::users::admin_reset_password),
        )
        .route(
            "/api/v1/users/:id/status",
            post(handlers::users::update_user_status),
        )
        // Devices
        .route("/api/v1/devices", get(handlers::devices::list_devices))
        .route("/api/v1/devices", post(handlers::devices::register_device))
        .route("/api/v1/devices/:id", get(handlers::devices::get_device))
        .route(
            "/api/v1/devices/:id",
            axum::routing::put(handlers::devices::update_device),
        )
        .route(
            "/api/v1/devices/:id",
            delete(handlers::devices::delete_device),
        )
        .route(
            "/api/v1/devices/register",
            post(handlers::devices::register_device),
        )
        .route(
            "/api/v1/devices/register/complete",
            post(handlers::devices::complete_device_registration),
        )
        .route(
            "/api/v1/devices/:id/command",
            post(handlers::devices::send_command),
        )
        .route(
            "/api/v1/devices/:id/config",
            axum::routing::put(handlers::devices::update_device_config),
        )
        .route(
            "/api/v1/devices/:id/capabilities",
            get(handlers::devices::get_device_capabilities),
        )
        .route(
            "/api/v1/devices/:id/health",
            get(handlers::devices::get_device_health),
        )
        .route(
            "/api/v1/devices/:id/status",
            get(handlers::devices::get_device_status),
        )
        .route(
            "/api/v1/devices/:id/telemetry",
            get(handlers::devices::get_device_telemetry),
        )
        .route(
            "/api/v1/devices/:id/telemetry",
            post(handlers::devices::record_device_telemetry),
        )
        // Discovery
        .route(
            "/api/v1/discovery/protocols",
            get(handlers::discovery::list_supported_protocols),
        )
        .route(
            "/api/v1/discovery/profiles",
            get(handlers::discovery::list_discovery_profiles),
        )
        .route(
            "/api/v1/discovery/profiles",
            post(handlers::discovery::create_discovery_profile),
        )
        .route(
            "/api/v1/discovery/profiles/:profile_id",
            get(handlers::discovery::get_discovery_profile),
        )
        .route(
            "/api/v1/discovery/profiles/:profile_id",
            put(handlers::discovery::update_discovery_profile),
        )
        .route(
            "/api/v1/discovery/profiles/:profile_id",
            delete(handlers::discovery::delete_discovery_profile),
        )
        .route(
            "/api/v1/discovery/profiles/:profile_id/scan",
            post(handlers::discovery::start_discovery_scan),
        )
        .route(
            "/api/v1/discovery/runs",
            get(handlers::discovery::list_discovery_runs),
        )
        .route(
            "/api/v1/discovery/runs/:run_id",
            get(handlers::discovery::get_discovery_run),
        )
        .route(
            "/api/v1/discovery/runs/:run_id/candidates",
            get(handlers::discovery::list_run_candidates),
        )
        .route(
            "/api/v1/discovery/candidates",
            get(handlers::discovery::list_discovery_candidates),
        )
        .route(
            "/api/v1/discovery/candidates/:candidate_id",
            get(handlers::discovery::get_discovery_candidate),
        )
        .route(
            "/api/v1/discovery/candidates/:candidate_id/approve",
            post(handlers::discovery::approve_discovery_candidate),
        )
        .route(
            "/api/v1/discovery/candidates/:candidate_id/ignore",
            post(handlers::discovery::ignore_discovery_candidate),
        )
        .route("/api/v1/messages", post(handlers::commands::send_message))
        .route(
            "/api/v1/messages/:message_id",
            get(handlers::commands::get_message_status),
        )
        // Scenarios
        .route(
            "/api/v1/scenarios",
            get(handlers::scenarios::list_scenarios),
        )
        .route(
            "/api/v1/scenarios",
            post(handlers::scenarios::create_scenario),
        )
        .route(
            "/api/v1/scenarios/:scenario_id",
            get(handlers::scenarios::get_scenario),
        )
        .route(
            "/api/v1/scenarios/:scenario_id",
            put(handlers::scenarios::update_scenario),
        )
        .route(
            "/api/v1/scenarios/:scenario_id",
            delete(handlers::scenarios::delete_scenario),
        )
        .route(
            "/api/v1/scenarios/:scenario_id/enable",
            post(handlers::scenarios::enable_scenario),
        )
        .route(
            "/api/v1/scenarios/:scenario_id/disable",
            post(handlers::scenarios::disable_scenario),
        )
        .route(
            "/api/v1/scenarios/:scenario_id/executions",
            get(handlers::scenarios::list_scenario_executions),
        )
        .route(
            "/api/v1/scenarios/executions/:execution_id",
            get(handlers::scenarios::get_scenario_execution),
        )
        .route(
            "/api/v1/scenarios/executions/cleanup",
            post(handlers::scenarios::cleanup_scenario_executions),
        )
        .route(
            "/api/v1/scenarios/execute",
            post(handlers::scenarios::execute_scenario),
        )
        // Automation - Rules
        .route(
            "/api/v1/automation/rules",
            post(handlers::automation::create_rule),
        )
        .route(
            "/api/v1/automation/rules",
            get(handlers::automation::list_rules),
        )
        .route(
            "/api/v1/automation/rules/evaluate",
            post(handlers::automation::evaluate_rules),
        )
        .route(
            "/api/v1/automation/rules/:rule_id",
            get(handlers::automation::get_rule),
        )
        .route(
            "/api/v1/automation/rules/:rule_id",
            put(handlers::automation::update_rule),
        )
        .route(
            "/api/v1/automation/rules/:rule_id",
            delete(handlers::automation::delete_rule),
        )
        .route(
            "/api/v1/automation/rules/:rule_id/state",
            post(handlers::automation::set_rule_state),
        )
        // Automation - Workflows
        .route(
            "/api/v1/automation/workflows",
            post(handlers::automation::create_workflow),
        )
        .route(
            "/api/v1/automation/workflows",
            get(handlers::automation::list_workflows),
        )
        .route(
            "/api/v1/automation/workflows/executions",
            get(handlers::automation::list_workflow_executions),
        )
        .route(
            "/api/v1/automation/workflows/executions/cleanup",
            post(handlers::automation::cleanup_workflow_executions),
        )
        .route(
            "/api/v1/automation/workflows/executions/:execution_id",
            get(handlers::automation::get_workflow_execution),
        )
        .route(
            "/api/v1/automation/workflows/executions/:execution_id/next",
            post(handlers::automation::execute_workflow_next_step),
        )
        .route(
            "/api/v1/automation/workflows/executions/:execution_id/run",
            post(handlers::automation::run_workflow_execution),
        )
        .route(
            "/api/v1/automation/workflows/executions/:execution_id/pause",
            post(handlers::automation::pause_workflow_execution),
        )
        .route(
            "/api/v1/automation/workflows/executions/:execution_id/resume",
            post(handlers::automation::resume_workflow_execution),
        )
        .route(
            "/api/v1/automation/workflows/executions/:execution_id/cancel",
            post(handlers::automation::cancel_workflow_execution),
        )
        .route(
            "/api/v1/automation/workflows/:workflow_id",
            get(handlers::automation::get_workflow),
        )
        .route(
            "/api/v1/automation/workflows/:workflow_id",
            put(handlers::automation::update_workflow),
        )
        .route(
            "/api/v1/automation/workflows/:workflow_id",
            delete(handlers::automation::delete_workflow),
        )
        .route(
            "/api/v1/automation/workflows/:workflow_id/state",
            post(handlers::automation::set_workflow_state),
        )
        .route(
            "/api/v1/automation/workflows/:workflow_id/executions",
            post(handlers::automation::start_workflow_execution),
        )
        // Protocol Adapters
        .route("/api/v1/adapters", get(handlers::adapters::list_adapters))
        .route("/api/v1/adapters", post(handlers::adapters::create_adapter))
        .route(
            "/api/v1/adapters/catalog",
            get(handlers::adapters::list_adapter_catalog),
        )
        .route("/api/v1/adapters/:id", get(handlers::adapters::get_adapter))
        .route(
            "/api/v1/adapters/:id",
            put(handlers::adapters::update_adapter),
        )
        .route(
            "/api/v1/adapters/:id",
            delete(handlers::adapters::delete_adapter),
        )
        .route(
            "/api/v1/adapters/:id/test",
            post(handlers::adapters::test_adapter),
        )
        .route(
            "/api/v1/adapters/:id/activate",
            post(handlers::adapters::activate_adapter),
        )
        .route(
            "/api/v1/adapters/:id/deactivate",
            post(handlers::adapters::deactivate_adapter),
        )
        .route(
            "/api/v1/adapters/:id/health",
            get(handlers::adapters::get_adapter_health),
        )
        .route(
            "/api/v1/adapters/:id/operations",
            get(handlers::adapters::list_adapter_operation_runs),
        )
        .route(
            "/api/v1/adapters/:id/operations",
            post(handlers::adapters::run_adapter_operation),
        )
        .route(
            "/api/v1/adapters/:id/operations/:run_id",
            get(handlers::adapters::get_adapter_operation_run),
        )
        .route(
            "/api/v1/adapters/http/test",
            post(handlers::adapters::test_http_adapter),
        )
        .route(
            "/api/v1/adapters/modbus/test",
            post(handlers::adapters::test_modbus_adapter),
        )
        .route(
            "/api/v1/adapters/modbus/read",
            post(handlers::adapters::read_modbus_registers),
        )
        .route(
            "/api/v1/adapters/opcua/test",
            post(handlers::adapters::test_opcua_adapter),
        )
        .route(
            "/api/v1/adapters/opcua/read",
            post(handlers::adapters::read_opcua_node),
        )
        .route(
            "/api/v1/adapters/webrtc/offer",
            post(handlers::adapters::create_webrtc_offer),
        )
        .route(
            "/api/v1/adapters/mqtt/test",
            post(handlers::adapters::test_mqtt_adapter),
        )
        .route(
            "/api/v1/adapters/mqtt/publish",
            post(handlers::adapters::mqtt_publish),
        )
        .route(
            "/api/v1/adapters/mqtt/subscribe-test",
            post(handlers::adapters::mqtt_subscribe_test),
        )
        .route(
            "/api/v1/adapters/websocket/test",
            post(handlers::adapters::test_websocket_adapter),
        )
        .route(
            "/api/v1/adapters/websocket/send-message",
            post(handlers::adapters::websocket_send_message),
        )
        .route(
            "/api/v1/adapters/grpc/test",
            post(handlers::adapters::test_grpc_adapter),
        )
        .route(
            "/api/v1/adapters/grpc/unary",
            post(handlers::adapters::grpc_unary_call),
        )
        .route(
            "/api/v1/adapters/coap/test",
            post(handlers::adapters::test_coap_adapter),
        )
        .route(
            "/api/v1/adapters/coap/request",
            post(handlers::adapters::coap_request),
        )
        .route(
            "/api/v1/adapters/bacnet/test",
            post(handlers::adapters::test_bacnet_adapter),
        )
        .route(
            "/api/v1/adapters/bacnet/read-property",
            post(handlers::adapters::bacnet_read_property),
        )
        .route(
            "/api/v1/adapters/bacnet/write-property",
            post(handlers::adapters::bacnet_write_property),
        )
        .route(
            "/api/v1/adapters/can/test",
            post(handlers::adapters::test_can_adapter),
        )
        .route(
            "/api/v1/adapters/can/read-frame",
            post(handlers::adapters::can_read_frame),
        )
        .route(
            "/api/v1/adapters/can/write-frame",
            post(handlers::adapters::can_write_frame),
        )
        .route(
            "/api/v1/adapters/kafka/test",
            post(handlers::adapters::test_kafka_adapter),
        )
        .route(
            "/api/v1/adapters/kafka/publish",
            post(handlers::adapters::kafka_publish),
        )
        .route(
            "/api/v1/adapters/kafka/metadata",
            post(handlers::adapters::kafka_fetch_metadata),
        )
        .route(
            "/api/v1/adapters/kafka/consume-test",
            post(handlers::adapters::kafka_consume_test),
        )
        .route(
            "/api/v1/adapters/amqp/test",
            post(handlers::adapters::test_amqp_adapter),
        )
        .route(
            "/api/v1/adapters/amqp/publish",
            post(handlers::adapters::amqp_publish),
        )
        .route(
            "/api/v1/adapters/amqp/declare-test",
            post(handlers::adapters::amqp_declare_test),
        )
        .route(
            "/api/v1/adapters/amqp/consume-test",
            post(handlers::adapters::amqp_consume_test),
        )
        // AI Agents
        .route(
            "/api/v1/ai/agents/register",
            post(handlers::ai::register_ai_agent),
        )
        .route("/api/v1/ai/agents", get(handlers::ai::list_ai_agents))
        .route("/api/v1/ai/providers", get(handlers::ai::list_providers))
        .route("/api/v1/ai/providers", post(handlers::ai::create_provider))
        .route(
            "/api/v1/ai/providers/:provider_id/test",
            post(handlers::ai::test_provider),
        )
        .route("/api/v1/ai/tools", get(handlers::ai::list_ai_tools))
        .route("/api/v1/ai/mcp", post(handlers::ai::mcp_endpoint))
        .route("/api/v1/ai/sessions", get(handlers::ai::list_ai_sessions))
        .route("/api/v1/ai/sessions", post(handlers::ai::create_ai_session))
        .route(
            "/api/v1/ai/sessions/:session_id",
            get(handlers::ai::get_ai_session),
        )
        .route(
            "/api/v1/ai/sessions/:session_id/messages",
            get(handlers::ai::get_ai_session_messages),
        )
        .route(
            "/api/v1/ai/sessions/:session_id/messages",
            post(handlers::ai::send_ai_interaction),
        )
        .route(
            "/api/v1/ai/sessions/:session_id/devices",
            post(handlers::ai::add_device_to_session),
        )
        .route(
            "/api/v1/ai/sessions/:session_id/terminate",
            post(handlers::ai::terminate_ai_session),
        )
        // Media Management
        .route("/api/v1/media/upload", post(handlers::media::upload_media))
        .route("/api/v1/media", get(handlers::media::list_media))
        .route("/api/v1/media/:id", get(handlers::media::get_media))
        .route("/api/v1/media/:id", delete(handlers::media::delete_media))
        // Streaming
        .route(
            "/api/v1/streaming/sessions",
            post(handlers::media::create_stream_session),
        )
        .route(
            "/api/v1/streaming/sessions/:id",
            get(handlers::media::get_stream_session),
        )
        // WebSocket
        .route("/ws", get(websocket::ws_handler))
        .route("/ws/devices", get(websocket::ws_handler))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive()),
        )
        .with_state(state)
}

/// Health check response
#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub timestamp: String,
}

/// Login request
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub grant_type: String,
    pub client_id: String,
    pub client_secret: Option<String>,
    pub scope: Option<String>,
    #[serde(default)]
    pub tenant_id: Option<String>,
}

/// Registration request
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub tenant_id: Option<String>,
    #[serde(default)]
    pub tenant_slug: Option<String>,
}

/// Login response
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub scope: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tenant_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    pub require_password_change: bool,
}

/// Device registration request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRegistrationRequest {
    pub device_id: String,
    pub device_type: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub capabilities: Vec<String>,
}

/// Device registration response
#[derive(Debug, Serialize)]
pub struct DeviceRegistrationResponse {
    pub device_id: String,
    pub challenge: String,
    pub expires_at: String,
}

/// Device list response
#[derive(Debug, Serialize)]
pub struct DeviceListResponse {
    pub devices: Vec<DeviceInfo>,
    pub total: usize,
}

/// Device information
#[derive(Debug, Serialize)]
pub struct DeviceInfo {
    pub device_id: String,
    pub name: String,
    pub device_type: String,
    pub status: String,
    pub last_seen: Option<String>,
}

/// Command request
#[derive(Debug, Deserialize)]
pub struct CommandRequest {
    pub action: String,
    pub parameters: Option<serde_json::Value>,
    pub priority: Option<String>,
}

/// Command response
#[derive(Debug, Serialize)]
pub struct CommandResponse {
    pub message_id: String,
    pub status: String,
    pub queued_at: String,
}

/// Error response wrapper for HTTP responses
#[derive(Debug)]
pub struct ApiError(pub UaipError);

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let error_response: ErrorResponse = self.0.into();

        let status = match error_response.code {
            uaip_core::error::ErrorCode::AuthenticationFailed => StatusCode::UNAUTHORIZED,
            uaip_core::error::ErrorCode::AuthorizationFailed => StatusCode::FORBIDDEN,
            uaip_core::error::ErrorCode::DeviceNotFound => StatusCode::NOT_FOUND,
            uaip_core::error::ErrorCode::ResourceNotFound => StatusCode::NOT_FOUND,
            uaip_core::error::ErrorCode::InvalidParameter => StatusCode::BAD_REQUEST,
            uaip_core::error::ErrorCode::RateLimitExceeded => StatusCode::TOO_MANY_REQUESTS,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };

        (status, Json(error_response)).into_response()
    }
}

impl From<UaipError> for ApiError {
    fn from(error: UaipError) -> Self {
        ApiError(error)
    }
}

impl ApiError {
    /// Create a bad request error
    pub fn bad_request(message: String) -> Self {
        ApiError(UaipError::InvalidParameter(message))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_state_creation() {
        let state = AppState::new();
        assert!(state.db_pool.is_none());
        assert!(state.redis_client.is_none());
        assert!(state.nats_client.is_none());
    }

    #[test]
    fn test_health_response_serialization() {
        let response = HealthResponse {
            status: "healthy".to_string(),
            version: "1.0.0".to_string(),
            timestamp: "2024-01-01T00:00:00Z".to_string(),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("healthy"));
        assert!(json.contains("1.0.0"));
    }

    #[test]
    fn test_login_request_deserialization() {
        let json = r#"{"grant_type":"client_credentials","client_id":"test","scope":"device:read","tenant_id":"00000000-0000-0000-0000-000000000001"}"#;
        let request: LoginRequest = serde_json::from_str(json).unwrap();

        assert_eq!(request.grant_type, "client_credentials");
        assert_eq!(request.client_id, "test");
        assert_eq!(request.scope, Some("device:read".to_string()));
        assert_eq!(
            request.tenant_id,
            Some("00000000-0000-0000-0000-000000000001".to_string())
        );
    }
}
