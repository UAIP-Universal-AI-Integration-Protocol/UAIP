// Integration Test Helpers for UAIP Hub

pub mod assertions;
pub mod client;
pub mod database;
pub mod fixtures;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Test context with shared resources.
#[derive(Clone)]
pub struct TestContext {
    pub base_url: String,
    pub db_pool: Option<sqlx::PgPool>,
    pub redis_client: Option<redis::Client>,
    pub http_client: reqwest::Client,
}

impl TestContext {
    /// Create a new test context.
    pub async fn new() -> anyhow::Result<Self> {
        init_tracing();

        let base_url =
            std::env::var("TEST_BASE_URL").unwrap_or_else(|_| "http://localhost:8443".to_string());

        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://uaip:uaip_password_dev@localhost:5432/uaip".to_string());
        let redis_url =
            std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string());

        let db_pool = match tokio::time::timeout(
            std::time::Duration::from_secs(2),
            sqlx::postgres::PgPoolOptions::new()
                .max_connections(3)
                .connect(&database_url),
        )
        .await
        {
            Ok(Ok(pool)) => Some(pool),
            _ => None,
        };

        let redis_client = redis::Client::open(redis_url).ok();

        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()?;

        Ok(Self {
            base_url,
            db_pool,
            redis_client,
            http_client,
        })
    }

    /// Best-effort cleanup of stateful dependencies.
    pub async fn cleanup(&self) -> anyhow::Result<()> {
        if let Some(pool) = &self.db_pool {
            let _ = sqlx::query(
                "TRUNCATE TABLE message_log, audit_log, entity_roles, users, devices, ai_agents RESTART IDENTITY CASCADE",
            )
            .execute(pool)
            .await;
        }

        if let Some(redis_client) = &self.redis_client {
            if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
                let _ = redis::cmd("FLUSHDB").query_async::<String>(&mut conn).await;
            }
        }

        Ok(())
    }

    /// Get HTTP client wrapper.
    pub fn client(&self) -> client::ApiClient {
        client::ApiClient::new(self.http_client.clone(), self.base_url.clone())
    }
}

fn init_tracing() {
    use std::sync::OnceLock;
    static TRACING: OnceLock<()> = OnceLock::new();

    let _ = TRACING.get_or_init(|| {
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| "integration_tests=info".into()),
            )
            .with(tracing_subscriber::fmt::layer().with_test_writer())
            .init();
    });
}

// Re-export common items.
pub use assertions::*;
pub use client::*;
pub use fixtures::*;
