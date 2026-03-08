//! CoAP Adapter
//!
//! Provides a lightweight CoAP-compatible adapter surface for UDP reachability
//! and request scaffolding.

use serde::{Deserialize, Serialize};
use tokio::net::UdpSocket;
use tokio::time::{timeout, Duration};
use uaip_core::error::{Result, UaipError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoapConfig {
    pub host: String,
    pub port: u16,
    #[serde(default = "default_use_dtls")]
    pub use_dtls: bool,
    #[serde(default = "default_connect_timeout_seconds")]
    pub connect_timeout_seconds: u64,
}

fn default_use_dtls() -> bool {
    false
}

fn default_connect_timeout_seconds() -> u64 {
    5
}

impl Default for CoapConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 5683,
            use_dtls: default_use_dtls(),
            connect_timeout_seconds: default_connect_timeout_seconds(),
        }
    }
}

pub struct CoapAdapter {
    config: CoapConfig,
}

impl CoapAdapter {
    pub fn new(config: CoapConfig) -> Result<Self> {
        if config.host.trim().is_empty() {
            return Err(UaipError::InvalidConfiguration(
                "CoAP host cannot be empty".to_string(),
            ));
        }
        Ok(Self { config })
    }

    pub fn get_config(&self) -> &CoapConfig {
        &self.config
    }

    pub async fn health_check(&self) -> Result<()> {
        let socket = UdpSocket::bind("0.0.0.0:0")
            .await
            .map_err(|e| UaipError::ConnectionError(format!("Failed to bind UDP socket: {}", e)))?;
        let endpoint = format!("{}:{}", self.config.host, self.config.port);
        timeout(
            Duration::from_secs(self.config.connect_timeout_seconds),
            socket.connect(&endpoint),
        )
        .await
        .map_err(|_| {
            UaipError::Timeout(format!(
                "Timed out connecting to CoAP endpoint {}",
                endpoint
            ))
        })?
        .map_err(|e| {
            UaipError::ConnectionError(format!(
                "Failed to connect to CoAP endpoint {}: {}",
                endpoint, e
            ))
        })?;
        Ok(())
    }

    pub async fn request(
        &self,
        method: &str,
        path: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value> {
        if method.trim().is_empty() || path.trim().is_empty() {
            return Err(UaipError::InvalidParameter(
                "CoAP method and path are required".to_string(),
            ));
        }

        self.health_check().await?;
        Ok(serde_json::json!({
            "method": method.to_uppercase(),
            "path": path,
            "payload": payload,
            "status": "accepted"
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_coap_config() {
        let config = CoapConfig::default();
        assert_eq!(config.port, 5683);
    }
}
