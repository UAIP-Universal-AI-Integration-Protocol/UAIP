// HTTP Client Wrapper for Integration Tests

use anyhow::{anyhow, Result};
use reqwest::{Client, Response};
use serde::{Deserialize, Serialize};

/// API Client for integration tests
#[derive(Clone)]
pub struct ApiClient {
    client: Client,
    base_url: String,
    token: Option<String>,
}

impl ApiClient {
    pub fn new(client: Client, base_url: String) -> Self {
        Self {
            client,
            base_url,
            token: None,
        }
    }

    /// Set authentication token
    pub fn with_token(mut self, token: String) -> Self {
        self.token = Some(token);
        self
    }

    /// Login and set bearer token.
    pub async fn login(&mut self, client_id: &str, client_secret: &str) -> Result<LoginResponse> {
        let response = self
            .post(
                "/api/v1/auth/login",
                &LoginRequest {
                    grant_type: "client_credentials".to_string(),
                    client_id: client_id.to_string(),
                    client_secret: client_secret.to_string(),
                    scope: None,
                },
            )
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow!("login failed with status {}: {}", status, body));
        }

        let login_resp: LoginResponse = response.json().await?;
        self.token = Some(login_resp.access_token.clone());
        Ok(login_resp)
    }

    /// GET request
    pub async fn get(&self, path: &str) -> Result<Response> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self.client.get(&url);

        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }

        Ok(req.send().await?)
    }

    /// POST request
    pub async fn post<T: Serialize>(&self, path: &str, body: &T) -> Result<Response> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self.client.post(&url).json(body);

        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }

        Ok(req.send().await?)
    }

    /// PUT request
    pub async fn put<T: Serialize>(&self, path: &str, body: &T) -> Result<Response> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self.client.put(&url).json(body);

        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }

        Ok(req.send().await?)
    }

    /// DELETE request
    pub async fn delete(&self, path: &str) -> Result<Response> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self.client.delete(&url);

        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }

        Ok(req.send().await?)
    }

    /// POST request expecting JSON response
    pub async fn post_json<T, R>(&self, path: &str, body: &T) -> Result<R>
    where
        T: Serialize,
        R: for<'de> Deserialize<'de>,
    {
        let response = self.post(path, body).await?;
        Ok(response.json().await?)
    }

    /// GET request expecting JSON response
    pub async fn get_json<R>(&self, path: &str) -> Result<R>
    where
        R: for<'de> Deserialize<'de>,
    {
        let response = self.get(path).await?;
        Ok(response.json().await?)
    }
}

#[derive(Debug, Serialize)]
pub struct LoginRequest {
    pub grant_type: String,
    pub client_id: String,
    pub client_secret: String,
    pub scope: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LoginResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub scope: Option<String>,
    pub refresh_token: Option<String>,
    pub require_password_change: bool,
}

#[derive(Debug, Serialize)]
pub struct DeviceRegistrationRequest {
    pub device_id: String,
    pub device_type: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub capabilities: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct DeviceRegistrationResponse {
    pub device_id: String,
    pub challenge: String,
    pub expires_at: String,
}

#[derive(Debug, Deserialize)]
pub struct Device {
    pub device_id: String,
    pub name: String,
    pub device_type: String,
    pub status: String,
    pub last_seen: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DeviceListResponse {
    pub devices: Vec<Device>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct DeviceCommandRequest {
    pub action: String,
    pub parameters: serde_json::Value,
    pub priority: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CommandResponse {
    pub message_id: String,
    pub status: String,
    pub queued_at: String,
}

#[derive(Debug, Serialize)]
pub struct MessageRequest {
    pub recipient_id: String,
    pub action: String,
    pub payload: serde_json::Value,
    pub qos_level: Option<i16>,
    pub priority: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MessageResponse {
    pub message_id: String,
    pub status: String,
    pub queued_at: String,
}

#[derive(Debug, Deserialize)]
pub struct MessageStatusResponse {
    pub message_id: String,
    pub status: String,
    pub recipient_id: String,
    pub action: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub uptime_seconds: u64,
}
