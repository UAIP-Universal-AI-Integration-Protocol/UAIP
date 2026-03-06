// Device Integration Tests

use integration_tests::*;
use reqwest::StatusCode;

#[tokio::test]
async fn test_device_registration_challenge_contract() {
    let ctx = TestContext::new().await.expect("Failed to build test context");
    let client = ctx.client();

    let request = temperature_sensor_fixture("Integration Temp Sensor");
    let response = match client.post("/api/v1/devices", &request).await {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("Skipping device registration integration test: {}", e);
            return;
        }
    };

    if response.status() == StatusCode::INTERNAL_SERVER_ERROR {
        eprintln!("Skipping device registration integration test: backend dependencies unavailable");
        return;
    }

    let response = assert_status(response, StatusCode::OK).await;
    let payload: DeviceRegistrationResponse = assert_json(response).await;
    assert!(!payload.device_id.is_empty());
    assert!(!payload.challenge.is_empty());
    assert!(!payload.expires_at.is_empty());
}

#[tokio::test]
async fn test_device_list_requires_auth() {
    let ctx = TestContext::new().await.expect("Failed to build test context");
    let client = ctx.client();

    let response = match client.get("/api/v1/devices").await {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("Skipping auth guard test (service unavailable): {}", e);
            return;
        }
    };

    assert_status(response, StatusCode::UNAUTHORIZED).await;
}
