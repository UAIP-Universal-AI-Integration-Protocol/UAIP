//! BACnet Adapter
//!
//! Provides a lightweight BACnet/IP-compatible adapter surface for UDP
//! reachability and property operation scaffolding.

use serde::{Deserialize, Serialize};
use tokio::net::UdpSocket;
use tokio::time::{timeout, Duration};
use uaip_core::error::{Result, UaipError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacnetConfig {
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub device_id: Option<u32>,
    #[serde(default = "default_network_number")]
    pub network_number: u16,
    #[serde(default = "default_connect_timeout_seconds")]
    pub connect_timeout_seconds: u64,
}

fn default_network_number() -> u16 {
    0
}

fn default_connect_timeout_seconds() -> u64 {
    5
}

impl Default for BacnetConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 47808,
            device_id: None,
            network_number: default_network_number(),
            connect_timeout_seconds: default_connect_timeout_seconds(),
        }
    }
}

pub struct BacnetAdapter {
    config: BacnetConfig,
}

impl BacnetAdapter {
    pub fn new(config: BacnetConfig) -> Result<Self> {
        if config.host.trim().is_empty() {
            return Err(UaipError::InvalidConfiguration(
                "BACnet host cannot be empty".to_string(),
            ));
        }
        Ok(Self { config })
    }

    pub fn get_config(&self) -> &BacnetConfig {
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
                "Timed out connecting to BACnet endpoint {}",
                endpoint
            ))
        })?
        .map_err(|e| {
            UaipError::ConnectionError(format!(
                "Failed to connect to BACnet endpoint {}: {}",
                endpoint, e
            ))
        })?;
        Ok(())
    }

    pub async fn read_property(
        &self,
        object_type: &str,
        object_instance: u32,
        property: &str,
    ) -> Result<serde_json::Value> {
        if object_type.trim().is_empty() || property.trim().is_empty() {
            return Err(UaipError::InvalidParameter(
                "BACnet object_type and property are required".to_string(),
            ));
        }
        self.health_check().await?;
        Ok(serde_json::json!({
            "object_type": object_type,
            "object_instance": object_instance,
            "property": property,
            "value": serde_json::Value::Null
        }))
    }

    pub async fn write_property(
        &self,
        object_type: &str,
        object_instance: u32,
        property: &str,
        value: serde_json::Value,
    ) -> Result<serde_json::Value> {
        if object_type.trim().is_empty() || property.trim().is_empty() {
            return Err(UaipError::InvalidParameter(
                "BACnet object_type and property are required".to_string(),
            ));
        }
        self.health_check().await?;
        Ok(serde_json::json!({
            "object_type": object_type,
            "object_instance": object_instance,
            "property": property,
            "value": value,
            "status": "accepted"
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_bacnet_config() {
        let config = BacnetConfig::default();
        assert_eq!(config.port, 47808);
    }
}
