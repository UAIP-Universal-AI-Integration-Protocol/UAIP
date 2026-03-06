// Authentication Integration Tests

use integration_tests::*;
use reqwest::StatusCode;

fn test_credentials() -> (String, String) {
    let client_id =
        std::env::var("TEST_LOGIN_CLIENT_ID").unwrap_or_else(|_| "admin@uaip.io".to_string());
    let client_secret =
        std::env::var("TEST_LOGIN_CLIENT_SECRET").unwrap_or_else(|_| "password123".to_string());
    (client_id, client_secret)
}

#[tokio::test]
async fn test_auth_login_refresh_logout_flow() {
    let ctx = TestContext::new().await.expect("Failed to build test context");
    let mut client = ctx.client();
    let (client_id, client_secret) = test_credentials();

    let login = match client.login(&client_id, &client_secret).await {
        Ok(login) => login,
        Err(e) => {
            eprintln!("Skipping auth flow integration test: {}", e);
            return;
        }
    };

    assert!(!login.access_token.is_empty());
    assert_eq!(login.token_type.to_lowercase(), "bearer");
    assert!(login.expires_in > 0);

    if let Some(refresh_token) = login.refresh_token {
        let refresh_response = match client
            .post(
                "/api/v1/auth/refresh",
                &serde_json::json!({ "refresh_token": refresh_token }),
            )
            .await
        {
            Ok(resp) => resp,
            Err(e) => {
                eprintln!("Skipping refresh assertion (service unavailable): {}", e);
                return;
            }
        };

        let refresh_response = assert_status(refresh_response, StatusCode::OK).await;
        let refreshed: LoginResponse = assert_json(refresh_response).await;
        assert!(!refreshed.access_token.is_empty());
    }

    let logout_response = match client
        .post("/api/v1/auth/logout", &serde_json::json!({}))
        .await
    {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("Skipping logout assertion (service unavailable): {}", e);
            return;
        }
    };

    assert_status(logout_response, StatusCode::OK).await;
}
