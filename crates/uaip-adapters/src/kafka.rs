//! Kafka Adapter
//!
//! Provides a lightweight Kafka-compatible adapter surface for connectivity
//! checks and basic operational scaffolding.

use serde::{Deserialize, Serialize};
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};
use uaip_core::error::{Result, UaipError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KafkaConfig {
    pub brokers: Vec<String>,
    pub client_id: String,
    #[serde(default = "default_connect_timeout_seconds")]
    pub connect_timeout_seconds: u64,
}

fn default_connect_timeout_seconds() -> u64 {
    5
}

impl Default for KafkaConfig {
    fn default() -> Self {
        Self {
            brokers: vec!["127.0.0.1:9092".to_string()],
            client_id: format!("uaip-kafka-{}", uuid::Uuid::new_v4()),
            connect_timeout_seconds: default_connect_timeout_seconds(),
        }
    }
}

pub struct KafkaAdapter {
    config: KafkaConfig,
}

impl KafkaAdapter {
    pub fn new(config: KafkaConfig) -> Result<Self> {
        if config.brokers.is_empty() {
            return Err(UaipError::InvalidConfiguration(
                "At least one Kafka broker must be configured".to_string(),
            ));
        }

        Ok(Self { config })
    }

    pub fn get_config(&self) -> &KafkaConfig {
        &self.config
    }

    pub async fn health_check(&self) -> Result<()> {
        let broker = self.config.brokers.first().ok_or_else(|| {
            UaipError::InvalidConfiguration("No Kafka broker configured".to_string())
        })?;

        timeout(
            Duration::from_secs(self.config.connect_timeout_seconds),
            TcpStream::connect(broker),
        )
        .await
        .map_err(|_| {
            UaipError::Timeout(format!("Timed out connecting to Kafka broker {}", broker))
        })?
        .map_err(|e| {
            UaipError::ConnectionError(format!(
                "Failed to connect to Kafka broker {}: {}",
                broker, e
            ))
        })?;

        Ok(())
    }

    pub async fn publish(
        &self,
        topic: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value> {
        if topic.trim().is_empty() {
            return Err(UaipError::InvalidParameter(
                "Kafka topic cannot be empty".to_string(),
            ));
        }

        self.health_check().await?;

        Ok(serde_json::json!({
            "topic": topic,
            "payload": payload,
            "client_id": self.config.client_id,
            "status": "accepted"
        }))
    }

    pub async fn fetch_metadata(&self) -> Result<serde_json::Value> {
        self.health_check().await?;

        Ok(serde_json::json!({
            "brokers": self.config.brokers,
            "client_id": self.config.client_id
        }))
    }

    pub async fn consume_test(&self, topic: &str) -> Result<serde_json::Value> {
        if topic.trim().is_empty() {
            return Err(UaipError::InvalidParameter(
                "Kafka topic cannot be empty".to_string(),
            ));
        }

        self.health_check().await?;

        Ok(serde_json::json!({
            "topic": topic,
            "status": "reachable"
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_kafka_config() {
        let config = KafkaConfig::default();
        assert!(!config.brokers.is_empty());
        assert!(!config.client_id.is_empty());
    }

    #[test]
    fn test_new_requires_broker() {
        let result = KafkaAdapter::new(KafkaConfig {
            brokers: vec![],
            ..KafkaConfig::default()
        });
        assert!(result.is_err());
    }
}
