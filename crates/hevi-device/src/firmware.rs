//! Firmware upgrade functionality

use sha2::{Digest, Sha256};

/// Firmware file information
#[derive(Debug, Clone)]
pub struct FirmwareFile {
    pub url: String,
    pub version: String,
    pub expected_checksum: String,
}

impl FirmwareFile {
    pub fn new(url: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            version: version.into(),
            expected_checksum: String::new(),
        }
    }

    pub fn with_checksum(mut self, checksum: impl Into<String>) -> Self {
        self.expected_checksum = checksum.into();
        self
    }
}

/// Firmware upgrade status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeStatus {
    Pending,
    Downloading,
    Verifying,
    Installing,
    Completed,
    Failed,
    RollingBack,
}

/// Firmware upgrade progress
#[derive(Debug, Clone)]
pub struct UpgradeProgress {
    pub status: UpgradeStatus,
    pub percentage: u8,
    pub message: String,
}

impl UpgradeProgress {
    pub fn new() -> Self {
        Self {
            status: UpgradeStatus::Pending,
            percentage: 0,
            message: String::new(),
        }
    }

    pub fn update(&mut self, status: UpgradeStatus, percentage: u8, message: impl Into<String>) {
        self.status = status;
        self.percentage = percentage.min(100);
        self.message = message.into();
    }
}

impl Default for UpgradeProgress {
    fn default() -> Self {
        Self::new()
    }
}

/// Calculate SHA256 checksum of data
pub fn calculate_checksum(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

/// Verify firmware checksum
pub fn verify_checksum(data: &[u8], expected: &str) -> bool {
    calculate_checksum(data) == expected.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_calculate_checksum() {
        let data = b"hello world";
        let checksum = calculate_checksum(data);
        assert_eq!(checksum.len(), 64); // SHA256 produces 64 hex chars
    }

    #[test]
    fn should_verify_correct_checksum() {
        let data = b"test data";
        let checksum = calculate_checksum(data);
        assert!(verify_checksum(data, &checksum));
    }

    #[test]
    fn should_reject_invalid_checksum() {
        let data = b"test data";
        assert!(!verify_checksum(data, "invalid_checksum"));
    }

    #[test]
    fn should_track_progress() {
        let mut progress = UpgradeProgress::new();
        assert_eq!(progress.status, UpgradeStatus::Pending);

        progress.update(UpgradeStatus::Downloading, 50, "Downloading...");
        assert_eq!(progress.status, UpgradeStatus::Downloading);
        assert_eq!(progress.percentage, 50);
    }
}
