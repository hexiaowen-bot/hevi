use chrono::{DateTime, Utc};
use hevi_core::types::DeviceId;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Device connection status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum DeviceStatus {
    Online,
    Offline,
    Unknown,
}

impl Default for DeviceStatus {
    fn default() -> Self {
        DeviceStatus::Unknown
    }
}

/// Device entity representing an IoT device
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Device {
    pub id: String, // DeviceId as string for SQL compatibility
    pub name: String,
    pub ip_address: String,
    pub model: String,
    pub firmware_version: String,
    pub status: DeviceStatus,
    pub last_seen: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Device {
    /// Create a new device
    pub fn new(
        id: DeviceId,
        name: impl Into<String>,
        ip_address: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: id.to_string(),
            name: name.into(),
            ip_address: ip_address.into(),
            model: model.into(),
            firmware_version: String::new(),
            status: DeviceStatus::Unknown,
            last_seen: now,
            created_at: now,
            updated_at: now,
        }
    }

    /// Get the device ID
    pub fn device_id(&self) -> DeviceId {
        self.id.parse().unwrap_or_default()
    }

    /// Update device status
    pub fn set_status(&mut self, status: DeviceStatus) {
        self.status = status;
        self.updated_at = Utc::now();
        if status == DeviceStatus::Online {
            self.last_seen = Utc::now();
        }
    }

    /// Check if device is online
    pub fn is_online(&self) -> bool {
        self.status == DeviceStatus::Online
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_device() {
        let device = Device::new(DeviceId::new(), "Test Device", "192.168.1.100", "T10");

        assert_eq!(device.name, "Test Device");
        assert_eq!(device.ip_address, "192.168.1.100");
        assert_eq!(device.model, "T10");
        assert_eq!(device.status, DeviceStatus::Unknown);
    }

    #[test]
    fn should_update_status() {
        let mut device = Device::new(DeviceId::new(), "Test", "192.168.1.1", "T10");
        let old_updated = device.updated_at;
        let old_last_seen = device.last_seen;

        std::thread::sleep(std::time::Duration::from_millis(10));
        device.set_status(DeviceStatus::Online);

        assert_eq!(device.status, DeviceStatus::Online);
        assert!(device.updated_at > old_updated);
        // When going online, last_seen should be updated to the same time as updated_at
        assert!(device.last_seen > old_last_seen);
    }

    #[test]
    fn should_check_online_status() {
        let mut device = Device::new(DeviceId::new(), "Test", "192.168.1.1", "T10");
        assert!(!device.is_online());

        device.set_status(DeviceStatus::Online);
        assert!(device.is_online());

        device.set_status(DeviceStatus::Offline);
        assert!(!device.is_online());
    }

    #[test]
    fn device_status_should_serialize() {
        let status = DeviceStatus::Online;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"online\"");
    }

    #[test]
    fn device_status_should_deserialize() {
        let status: DeviceStatus = serde_json::from_str("\"offline\"").unwrap();
        assert_eq!(status, DeviceStatus::Offline);
    }
}
