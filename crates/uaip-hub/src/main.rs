//! UAIP Hub - Main Hub Service
//!
//! The central orchestration service that coordinates all components.

use anyhow::Result;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use uaip_hub::{
    api::rest::{create_router, AppState},
    config::AppConfig,
    health::HealthChecker,
    middleware::{
        auth_middleware, logging_middleware, rate_limit_middleware, RateLimitConfig, RateLimitLayer,
    },
    shutdown::shutdown_signal,
};

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Initialize structured logging with tracing
    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "uaip_hub=info,tower_http=info,axum=info".into()),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_level(true)
                .with_thread_ids(true)
                .with_thread_names(true),
        )
        .init();

    tracing::info!(version = env!("CARGO_PKG_VERSION"), "UAIP Hub starting");

    let app_config = AppConfig::load().unwrap_or_else(|e| {
        tracing::warn!("Failed to load config/default.toml: {}", e);
        AppConfig::default()
    });

    let database_url = std::env::var("DATABASE_URL")
        .ok()
        .or_else(|| (!app_config.database.url.is_empty()).then(|| app_config.database.url.clone()));

    let redis_url = std::env::var("REDIS_URL")
        .ok()
        .or_else(|| (!app_config.redis.url.is_empty()).then(|| app_config.redis.url.clone()));

    let nats_url = std::env::var("NATS_URL")
        .ok()
        .or_else(|| (!app_config.nats.url.is_empty()).then(|| app_config.nats.url.clone()));

    // Initialize database connection (optional)
    let db_pool = match database_url {
        Some(url) => {
            tracing::info!("Connecting to PostgreSQL database...");
            match sqlx::postgres::PgPoolOptions::new()
                .max_connections(app_config.database.max_connections)
                .connect(&url)
                .await
            {
                Ok(pool) => {
                    tracing::info!("PostgreSQL connection established");

                    // Run migrations
                    tracing::info!("Running database migrations...");
                    match sqlx::migrate!("../../migrations").run(&pool).await {
                        Ok(_) => tracing::info!("Migrations applied successfully"),
                        Err(e) => tracing::error!("Failed to apply migrations: {}", e),
                    }

                    Some(pool)
                }
                Err(e) => {
                    tracing::warn!("Failed to connect to PostgreSQL: {}", e);
                    tracing::warn!("Continuing without database connection");
                    None
                }
            }
        }
        None => {
            tracing::info!("DATABASE_URL not set, skipping PostgreSQL connection");
            None
        }
    };

    // Initialize Redis connection (optional)
    let redis_client = match redis_url {
        Some(url) => {
            tracing::info!("Connecting to Redis...");
            match redis::Client::open(url.as_str()) {
                Ok(client) => {
                    // Test the connection
                    match client.get_multiplexed_async_connection().await {
                        Ok(_) => {
                            tracing::info!("Redis connection established");
                            Some(client)
                        }
                        Err(e) => {
                            tracing::warn!("Failed to connect to Redis: {}", e);
                            tracing::warn!("Continuing without Redis connection");
                            None
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to create Redis client: {}", e);
                    None
                }
            }
        }
        None => {
            tracing::info!("REDIS_URL not set, skipping Redis connection");
            None
        }
    };

    // Initialize NATS connection (optional)
    let nats_client = match nats_url {
        Some(url) => {
            tracing::info!("Connecting to NATS...");
            match async_nats::connect(&url).await {
                Ok(client) => {
                    tracing::info!("NATS connection established");
                    Some(client)
                }
                Err(e) => {
                    tracing::warn!("Failed to connect to NATS: {}", e);
                    tracing::warn!("Continuing without NATS connection");
                    None
                }
            }
        }
        None => {
            tracing::info!("NATS_URL not set, skipping NATS connection");
            None
        }
    };

    // Create application state with connections
    let mut state = AppState::new();
    if let Some(pool) = db_pool.clone() {
        state = state.with_db(pool);
    }
    if let Some(client) = redis_client.clone() {
        state = state.with_redis(client);
    }
    if let Some(client) = nats_client.clone() {
        state = state.with_nats(client);
    }
    let state = Arc::new(state);

    // Create health checker with connections
    let mut health_checker = HealthChecker::new();
    if let Some(pool) = db_pool {
        health_checker = health_checker.with_db(pool);
    }
    if let Some(client) = redis_client {
        health_checker = health_checker.with_redis(client);
    }
    if let Some(client) = nats_client {
        health_checker = health_checker.with_nats(client);
    }
    let health_checker = Arc::new(health_checker);

    // Create rate limiter
    let rate_limiter = RateLimitLayer::new(RateLimitConfig {
        max_requests: app_config.security.rate_limit_per_minute,
        window_duration: Duration::from_secs(60),
        burst_size: app_config.security.rate_limit_burst,
    });

    // Spawn rate limiter cleanup task
    let cleanup_limiter = rate_limiter.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(300)); // 5 minutes
        loop {
            interval.tick().await;
            cleanup_limiter.cleanup_old_buckets().await;
            tracing::debug!("Rate limiter buckets cleaned up");
        }
    });

    // Create router with all middleware
    let app = create_router(state)
        .layer(axum::middleware::from_fn(logging_middleware))
        .layer(axum::middleware::from_fn(auth_middleware))
        .layer(axum::middleware::from_fn_with_state(
            rate_limiter.clone(),
            rate_limit_middleware,
        ))
        .layer(axum::Extension(health_checker));

    // Bind to address
    let addr: SocketAddr =
        format!("{}:{}", app_config.server.host, app_config.server.port).parse()?;
    tracing::info!(
        address = %addr,
        "HTTP server listening"
    );

    // Start server with graceful shutdown
    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("UAIP Hub shut down gracefully");

    Ok(())
}
