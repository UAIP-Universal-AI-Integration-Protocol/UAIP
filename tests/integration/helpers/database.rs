// Database Test Helpers

use sqlx::PgPool;
use uuid::Uuid;

/// Database test helper
pub struct DatabaseHelper<'a> {
    pool: &'a PgPool,
}

impl<'a> DatabaseHelper<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    /// Insert a test user.
    pub async fn insert_user(
        &self,
        email: &str,
        name: &str,
        password_hash: &str,
        role: &str,
    ) -> anyhow::Result<Uuid> {
        let id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO users (id, email, name, password_hash, role, active, require_password_change)
             VALUES ($1, $2, $3, $4, $5, true, false)",
        )
        .bind(id)
        .bind(email)
        .bind(name)
        .bind(password_hash)
        .bind(role)
        .execute(self.pool)
        .await?;
        Ok(id)
    }

    /// Insert a test device.
    pub async fn insert_device(
        &self,
        device_id: &str,
        manufacturer: &str,
        model: &str,
        status: &str,
    ) -> anyhow::Result<Uuid> {
        let id = Uuid::new_v4();
        let mac = format!(
            "02:00:00:{:02x}:{:02x}:{:02x}",
            id.as_bytes()[0],
            id.as_bytes()[1],
            id.as_bytes()[2]
        );

        sqlx::query(
            "INSERT INTO devices (
                id, device_id, mac_address, manufacturer, model,
                firmware_version, status, capabilities, metadata
             )
             VALUES ($1, $2, $3, $4, $5, $6, $7, '[]'::jsonb, '{}'::jsonb)",
        )
        .bind(id)
        .bind(device_id)
        .bind(mac)
        .bind(manufacturer)
        .bind(model)
        .bind("1.0.0")
        .bind(status)
        .execute(self.pool)
        .await?;

        Ok(id)
    }

    /// Insert a test message.
    pub async fn insert_message(
        &self,
        sender_id: &str,
        recipient_id: &str,
        action: &str,
        payload: serde_json::Value,
        status: &str,
    ) -> anyhow::Result<String> {
        let id = Uuid::new_v4();
        let message_id = format!("msg_{}", Uuid::new_v4());
        let correlation_id = Uuid::new_v4().to_string();

        sqlx::query(
            "INSERT INTO message_log (
                id, message_id, correlation_id, sender_id, recipient_id,
                action, qos_level, priority, status, payload
             )
             VALUES ($1, $2, $3, $4, $5, $6, 1, 'normal', $7, $8)",
        )
        .bind(id)
        .bind(&message_id)
        .bind(correlation_id)
        .bind(sender_id)
        .bind(recipient_id)
        .bind(action)
        .bind(status)
        .bind(payload)
        .execute(self.pool)
        .await?;

        Ok(message_id)
    }

    /// Count devices.
    pub async fn count_devices(&self) -> anyhow::Result<i64> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM devices")
            .fetch_one(self.pool)
            .await?;
        Ok(count)
    }

    /// Count messages.
    pub async fn count_messages(&self) -> anyhow::Result<i64> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM message_log")
            .fetch_one(self.pool)
            .await?;
        Ok(count)
    }

    /// Delete test data.
    pub async fn cleanup(&self) -> anyhow::Result<()> {
        sqlx::query(
            "TRUNCATE TABLE message_log, audit_log, entity_roles, users, devices, ai_agents RESTART IDENTITY CASCADE",
        )
        .execute(self.pool)
        .await?;
        Ok(())
    }
}
