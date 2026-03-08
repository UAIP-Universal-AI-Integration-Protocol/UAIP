//! CAN Adapter
//!
//! Provides a lightweight CAN gateway adapter surface for TCP reachability and
//! frame operation scaffolding.

use serde::{Deserialize, Serialize};
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};
use uaip_core::error::{Result, UaipError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanConfig {
    pub gateway_address: String,
    #[serde(default = "default_bus")]
    pub bus: String,
    #[serde(default = "default_connect_timeout_seconds")]
    pub connect_timeout_seconds: u64,
}

fn default_bus() -> String {
    "can0".to_string()
}

fn default_connect_timeout_seconds() -> u64 {
    5
}

impl Default for CanConfig {
    fn default() -> Self {
        Self {
            gateway_address: "127.0.0.1:29536".to_string(),
            bus: default_bus(),
            connect_timeout_seconds: default_connect_timeout_seconds(),
        }
    }
}

pub struct CanAdapter {
    config: CanConfig,
}

impl CanAdapter {
    pub fn new(config: CanConfig) -> Result<Self> {
        if config.gateway_address.trim().is_empty() {
            return Err(UaipError::InvalidConfiguration(
                "CAN gateway_address cannot be empty".to_string(),
            ));
        }
        Ok(Self { config })
    }

    pub fn get_config(&self) -> &CanConfig {
        &self.config
    }

    pub async fn health_check(&self) -> Result<()> {
        timeout(
            Duration::from_secs(self.config.connect_timeout_seconds),
            TcpStream::connect(&self.config.gateway_address),
        )
        .await
        .map_err(|_| {
            UaipError::Timeout(format!(
                "Timed out connecting to CAN gateway {}",
                self.config.gateway_address
            ))
        })?
        .map_err(|e| {
            UaipError::ConnectionError(format!(
                "Failed to connect to CAN gateway {}: {}",
                self.config.gateway_address, e
            ))
        })?;
        Ok(())
    }

    pub async fn read_frame(&self, frame_id: u32) -> Result<serde_json::Value> {
        self.health_check().await?;
        Ok(serde_json::json!({
            "bus": self.config.bus,
            "frame_id": frame_id,
            "data": []
        }))
    }

    pub async fn write_frame(&self, frame_id: u32, data: Vec<u8>) -> Result<serde_json::Value> {
        self.health_check().await?;
        Ok(serde_json::json!({
            "bus": self.config.bus,
            "frame_id": frame_id,
            "data": data,
            "status": "accepted"
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_can_config() {
        let config = CanConfig::default();
        assert_eq!(config.bus, "can0");
    }
}
