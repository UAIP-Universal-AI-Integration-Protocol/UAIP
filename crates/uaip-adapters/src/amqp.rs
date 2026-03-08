//! AMQP Adapter
//!
//! Provides a lightweight AMQP-compatible adapter surface for connectivity
//! checks and basic operational scaffolding.

use serde::{Deserialize, Serialize};
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};
use uaip_core::error::{Result, UaipError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmqpConfig {
    pub host: String,
    pub port: u16,
    #[serde(default = "default_virtual_host")]
    pub virtual_host: String,
    #[serde(default = "default_exchange")]
    pub exchange: String,
    #[serde(default = "default_connect_timeout_seconds")]
    pub connect_timeout_seconds: u64,
}

fn default_virtual_host() -> String {
    "/".to_string()
}

fn default_exchange() -> String {
    "uaip".to_string()
}

fn default_connect_timeout_seconds() -> u64 {
    5
}

impl Default for AmqpConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 5672,
            virtual_host: default_virtual_host(),
            exchange: default_exchange(),
            connect_timeout_seconds: default_connect_timeout_seconds(),
        }
    }
}

pub struct AmqpAdapter {
    config: AmqpConfig,
}

impl AmqpAdapter {
    pub fn new(config: AmqpConfig) -> Result<Self> {
        if config.host.trim().is_empty() {
            return Err(UaipError::InvalidConfiguration(
                "AMQP host cannot be empty".to_string(),
            ));
        }

        Ok(Self { config })
    }

    pub fn get_config(&self) -> &AmqpConfig {
        &self.config
    }

    pub async fn health_check(&self) -> Result<()> {
        let endpoint = format!("{}:{}", self.config.host, self.config.port);
        timeout(
            Duration::from_secs(self.config.connect_timeout_seconds),
            TcpStream::connect(&endpoint),
        )
        .await
        .map_err(|_| {
            UaipError::Timeout(format!(
                "Timed out connecting to AMQP endpoint {}",
                endpoint
            ))
        })?
        .map_err(|e| {
            UaipError::ConnectionError(format!(
                "Failed to connect to AMQP endpoint {}: {}",
                endpoint, e
            ))
        })?;

        Ok(())
    }

    pub async fn publish(
        &self,
        routing_key: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value> {
        if routing_key.trim().is_empty() {
            return Err(UaipError::InvalidParameter(
                "AMQP routing_key cannot be empty".to_string(),
            ));
        }

        self.health_check().await?;

        Ok(serde_json::json!({
            "exchange": self.config.exchange,
            "routing_key": routing_key,
            "payload": payload,
            "status": "accepted"
        }))
    }

    pub async fn declare_test(&self, queue: &str) -> Result<serde_json::Value> {
        if queue.trim().is_empty() {
            return Err(UaipError::InvalidParameter(
                "AMQP queue cannot be empty".to_string(),
            ));
        }

        self.health_check().await?;

        Ok(serde_json::json!({
            "queue": queue,
            "status": "reachable"
        }))
    }

    pub async fn consume_test(&self, queue: &str) -> Result<serde_json::Value> {
        self.declare_test(queue).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_amqp_config() {
        let config = AmqpConfig::default();
        assert_eq!(config.port, 5672);
        assert_eq!(config.virtual_host, "/");
    }
}
