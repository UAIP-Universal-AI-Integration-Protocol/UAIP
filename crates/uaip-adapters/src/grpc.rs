//! gRPC Adapter
//!
//! Provides a lightweight gRPC-compatible adapter surface for endpoint
//! reachability and unary call scaffolding.

use serde::{Deserialize, Serialize};
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};
use uaip_core::error::{Result, UaipError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrpcConfig {
    pub endpoint: String,
    #[serde(default = "default_use_tls")]
    pub use_tls: bool,
    #[serde(default = "default_connect_timeout_seconds")]
    pub connect_timeout_seconds: u64,
}

fn default_use_tls() -> bool {
    false
}

fn default_connect_timeout_seconds() -> u64 {
    5
}

fn normalize_endpoint(endpoint: &str) -> &str {
    endpoint
        .strip_prefix("http://")
        .or_else(|| endpoint.strip_prefix("https://"))
        .unwrap_or(endpoint)
}

impl Default for GrpcConfig {
    fn default() -> Self {
        Self {
            endpoint: "http://127.0.0.1:50051".to_string(),
            use_tls: default_use_tls(),
            connect_timeout_seconds: default_connect_timeout_seconds(),
        }
    }
}

pub struct GrpcAdapter {
    config: GrpcConfig,
}

impl GrpcAdapter {
    pub fn new(config: GrpcConfig) -> Result<Self> {
        if config.endpoint.trim().is_empty() {
            return Err(UaipError::InvalidConfiguration(
                "gRPC endpoint cannot be empty".to_string(),
            ));
        }
        Ok(Self { config })
    }

    pub fn get_config(&self) -> &GrpcConfig {
        &self.config
    }

    pub async fn health_check(&self) -> Result<()> {
        let endpoint = normalize_endpoint(&self.config.endpoint);
        timeout(
            Duration::from_secs(self.config.connect_timeout_seconds),
            TcpStream::connect(endpoint),
        )
        .await
        .map_err(|_| {
            UaipError::Timeout(format!(
                "Timed out connecting to gRPC endpoint {}",
                endpoint
            ))
        })?
        .map_err(|e| {
            UaipError::ConnectionError(format!(
                "Failed to connect to gRPC endpoint {}: {}",
                endpoint, e
            ))
        })?;
        Ok(())
    }

    pub async fn unary_call(
        &self,
        service: &str,
        method: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value> {
        if service.trim().is_empty() || method.trim().is_empty() {
            return Err(UaipError::InvalidParameter(
                "gRPC service and method are required".to_string(),
            ));
        }

        self.health_check().await?;
        Ok(serde_json::json!({
            "service": service,
            "method": method,
            "payload": payload,
            "status": "accepted"
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_grpc_config() {
        let config = GrpcConfig::default();
        assert!(config.endpoint.contains("50051"));
    }
}
