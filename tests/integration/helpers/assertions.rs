// Custom Assertions for Integration Tests

use reqwest::{Response, StatusCode};
use serde::de::DeserializeOwned;

/// Assert response has expected status code.
pub async fn assert_status(response: Response, expected: StatusCode) -> Response {
    let actual = response.status();
    assert_eq!(
        actual, expected,
        "Expected status {}, got {}",
        expected, actual
    );
    response
}

/// Assert response is successful (2xx).
pub async fn assert_success(response: Response) -> Response {
    let status = response.status();
    assert!(
        status.is_success(),
        "Expected successful response, got {}",
        status
    );
    response
}

/// Assert response is client error (4xx).
pub async fn assert_client_error(response: Response) -> Response {
    let status = response.status();
    assert!(
        status.is_client_error(),
        "Expected client error response, got {}",
        status
    );
    response
}

/// Assert response is server error (5xx).
pub async fn assert_server_error(response: Response) -> Response {
    let status = response.status();
    assert!(
        status.is_server_error(),
        "Expected server error response, got {}",
        status
    );
    response
}

/// Assert response contains JSON and deserialize.
pub async fn assert_json<T: DeserializeOwned>(response: Response) -> T {
    response
        .json()
        .await
        .expect("Failed to deserialize JSON response")
}

/// Assert response body contains a substring.
pub async fn assert_body_contains(response: Response, needle: &str) {
    let body = response.text().await.expect("Failed to read response body");
    assert!(
        body.contains(needle),
        "Expected response to contain '{}', got: {}",
        needle,
        body
    );
}

/// Assert two values are approximately equal (for f64).
pub fn assert_approx_eq(actual: f64, expected: f64, tolerance: f64) {
    let diff = (actual - expected).abs();
    assert!(
        diff <= tolerance,
        "Expected {} to be approximately equal to {} (tolerance: {}), difference: {}",
        actual,
        expected,
        tolerance,
        diff
    );
}

/// Assert vector contains element.
pub fn assert_contains_element<T: PartialEq + std::fmt::Debug>(vec: &[T], element: &T) {
    assert!(
        vec.contains(element),
        "Expected vector to contain {:?}, got {:?}",
        element,
        vec
    );
}

/// Assert vector length.
pub fn assert_length<T>(vec: &[T], expected: usize) {
    assert_eq!(
        vec.len(),
        expected,
        "Expected vector length {}, got {}",
        expected,
        vec.len()
    );
}
