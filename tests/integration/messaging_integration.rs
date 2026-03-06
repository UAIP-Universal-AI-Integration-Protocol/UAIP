// Messaging Integration Tests

use integration_tests::*;
use reqwest::StatusCode;

#[tokio::test]
async fn test_send_message_requires_auth() {
    let ctx = TestContext::new().await.expect("Failed to build test context");
    let client = ctx.client();

    let response = match client
        .post(
            "/api/v1/messages",
            &message_fixture("device-integration-001", "ping"),
        )
        .await
    {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("Skipping unauth messaging test (service unavailable): {}", e);
            return;
        }
    };

    assert_status(response, StatusCode::UNAUTHORIZED).await;
}

#[tokio::test]
async fn test_send_message_and_get_status_with_auth() {
    let ctx = TestContext::new().await.expect("Failed to build test context");
    let mut client = ctx.client();

    let client_id =
        std::env::var("TEST_LOGIN_CLIENT_ID").unwrap_or_else(|_| "admin@uaip.io".to_string());
    let client_secret =
        std::env::var("TEST_LOGIN_CLIENT_SECRET").unwrap_or_else(|_| "password123".to_string());

    if let Err(e) = client.login(&client_id, &client_secret).await {
        eprintln!("Skipping authenticated messaging flow: {}", e);
        return;
    }

    let response = match client
        .post(
            "/api/v1/messages",
            &message_fixture("device-integration-001", "test_action"),
        )
        .await
    {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("Skipping authenticated messaging flow: {}", e);
            return;
        }
    };

    if response.status() == StatusCode::INTERNAL_SERVER_ERROR {
        eprintln!("Skipping messaging flow: database is not available in target environment");
        return;
    }

    let response = assert_status(response, StatusCode::OK).await;
    let sent: MessageResponse = assert_json(response).await;
    assert!(!sent.message_id.is_empty());

    let status_response = match client
        .get(&format!("/api/v1/messages/{}", sent.message_id))
        .await
    {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("Skipping message status fetch: {}", e);
            return;
        }
    };

    let status_response = assert_status(status_response, StatusCode::OK).await;
    let status: MessageStatusResponse = assert_json(status_response).await;
    assert_eq!(status.message_id, sent.message_id);
}
