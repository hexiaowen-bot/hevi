use serde::{Deserialize, Serialize};

/// Information about a discovered device
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeviceInfo {
    pub ip_address: String,
    pub mac_address: Option<String>,
    pub model: String,
    pub firmware_version: String,
    pub is_openfang: bool,
}

impl DeviceInfo {
    /// Create a new DeviceInfo
    pub fn new(ip_address: impl Into<String>) -> Self {
        Self {
            ip_address: ip_address.into(),
            mac_address: None,
            model: String::new(),
            firmware_version: String::new(),
            is_openfang: false,
        }
    }

    /// Check if this is a valid OpenFang device
    pub fn is_valid_openfang(&self) -> bool {
        self.is_openfang && !self.model.is_empty() && !self.firmware_version.is_empty()
    }

    /// Set device as OpenFang device
    pub fn set_openfang(&mut self, model: impl Into<String>, firmware_version: impl Into<String>) {
        self.is_openfang = true;
        self.model = model.into();
        self.firmware_version = firmware_version.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_device_info() {
        let info = DeviceInfo::new("192.168.1.1");
        assert_eq!(info.ip_address, "192.168.1.1");
        assert!(info.mac_address.is_none());
        assert!(!info.is_openfang);
    }

    #[test]
    fn should_set_openfang() {
        let mut info = DeviceInfo::new("192.168.1.1");
        info.set_openfang("T10", "1.0.0");

        assert!(info.is_openfang);
        assert_eq!(info.model, "T10");
        assert_eq!(info.firmware_version, "1.0.0");
        assert!(info.is_valid_openfang());
    }

    #[test]
    fn should_not_be_valid_without_model() {
        let mut info = DeviceInfo::new("192.168.1.1");
        info.is_openfang = true;
        // model is empty
        assert!(!info.is_valid_openfang());
    }

    #[test]
    fn should_not_be_valid_without_firmware() {
        let mut info = DeviceInfo::new("192.168.1.1");
        info.is_openfang = true;
        info.model = "T10".to_string();
        // firmware_version is empty
        assert!(!info.is_valid_openfang());
    }

    #[test]
    fn should_not_be_valid_if_not_openfang() {
        let info = DeviceInfo::new("192.168.1.1");
        assert!(!info.is_valid_openfang());
    }
}
