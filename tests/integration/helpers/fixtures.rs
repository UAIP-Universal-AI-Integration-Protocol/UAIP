// Test Fixtures for Integration Tests

use crate::client::{DeviceCommandRequest, DeviceRegistrationRequest, MessageRequest};
use uuid::Uuid;

/// Create a generic device registration fixture.
pub fn device_fixture(name: &str, device_type: &str) -> DeviceRegistrationRequest {
    DeviceRegistrationRequest {
        device_id: format!("device-{}", Uuid::new_v4()),
        device_type: device_type.to_string(),
        name: name.to_string(),
        manufacturer: Some("TestCorp".to_string()),
        model: Some("Model-X".to_string()),
        capabilities: vec!["temperature".to_string(), "humidity".to_string()],
    }
}

/// Create a temperature sensor fixture.
pub fn temperature_sensor_fixture(name: &str) -> DeviceRegistrationRequest {
    DeviceRegistrationRequest {
        device_id: format!("temp-{}", Uuid::new_v4()),
        device_type: "temperature_sensor".to_string(),
        name: name.to_string(),
        manufacturer: Some("SensorLabs".to_string()),
        model: Some("TS-100".to_string()),
        capabilities: vec!["temperature_reading".to_string()],
    }
}

/// Create a smart light fixture.
pub fn smart_light_fixture(name: &str) -> DeviceRegistrationRequest {
    DeviceRegistrationRequest {
        device_id: format!("light-{}", Uuid::new_v4()),
        device_type: "light".to_string(),
        name: name.to_string(),
        manufacturer: Some("LightCo".to_string()),
        model: Some("LX-20".to_string()),
        capabilities: vec!["on_off".to_string(), "brightness".to_string()],
    }
}

/// Create a command fixture.
pub fn command_fixture(action: &str) -> DeviceCommandRequest {
    DeviceCommandRequest {
        action: action.to_string(),
        parameters: serde_json::json!({}),
        priority: Some("normal".to_string()),
    }
}

/// Create a message fixture.
pub fn message_fixture(recipient_id: &str, action: &str) -> MessageRequest {
    MessageRequest {
        recipient_id: recipient_id.to_string(),
        action: action.to_string(),
        payload: serde_json::json!({
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "value": 42
        }),
        qos_level: Some(1),
        priority: Some("normal".to_string()),
    }
}
