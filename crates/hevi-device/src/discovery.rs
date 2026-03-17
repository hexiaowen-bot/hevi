use crate::device_info::DeviceInfo;
use crate::scanner::NetworkScanner;
use std::time::{Duration, Instant};
use tracing::{info, debug, warn};

/// Device discovery service
#[derive(Debug, Clone)]
pub struct DiscoveryService {
    scanner: NetworkScanner,
    timeout: Duration,
}

impl DiscoveryService {
    /// Create a new discovery service
    pub fn new(concurrency: usize, timeout_secs: u64) -> Self {
        Self {
            scanner: NetworkScanner::new(concurrency),
            timeout: Duration::from_secs(timeout_secs),
        }
    }

    /// Discover devices in a subnet
    /// Returns devices that responded to probes within the timeout
    pub async fn discover(
        &self,
        subnet: &str,
    ) -> Result<Vec<DeviceInfo>, DiscoveryError> {
        let start = Instant::now();
        info!("Starting device discovery in {}", subnet);

        let result = tokio::time::timeout(
            self.timeout,
            self.scanner.scan_subnet(subnet)
        ).await;

        match result {
            Ok(Ok(devices)) => {
                let elapsed = start.elapsed();
                info!(
                    "Discovery completed in {:?}: found {} devices",
                    elapsed,
                    devices.len()
                );
                Ok(devices)
            }
            Ok(Err(e)) => {
                warn!("Discovery failed: {}", e);
                Err(DiscoveryError::ScanFailed(e))
            }
            Err(_) => {
                warn!("Discovery timed out after {:?}", self.timeout);
                Err(DiscoveryError::Timeout)
            }
        }
    }

    /// Get the configured timeout
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// Get the scanner
    pub fn scanner(&self) -> &NetworkScanner {
        &self.scanner
    }
}

impl Default for DiscoveryService {
    fn default() -> Self {
        Self::new(50, 30)
    }
}

/// Discovery error types
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum DiscoveryError {
    #[error("Discovery timed out")]
    Timeout,
    
    #[error("Scan failed: {0}")]
    ScanFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_service_with_defaults() {
        let service = DiscoveryService::default();
        assert_eq!(service.timeout(), Duration::from_secs(30));
        assert_eq!(service.scanner().concurrency(), 50);
    }

    #[test]
    fn should_create_service_with_custom_params() {
        let service = DiscoveryService::new(100, 60);
        assert_eq!(service.timeout(), Duration::from_secs(60));
        assert_eq!(service.scanner().concurrency(), 100);
    }

    #[test]
    fn discovery_error_should_display_correctly() {
        let err = DiscoveryError::Timeout;
        assert_eq!(err.to_string(), "Discovery timed out");

        let err = DiscoveryError::ScanFailed("network error".to_string());
        assert_eq!(err.to_string(), "Scan failed: network error");
    }

    #[tokio::test]
    async fn should_complete_within_timeout() {
        let service = DiscoveryService::new(50, 5);
        let start = Instant::now();
        
        // Use a small subnet that should complete quickly
        let result = service.discover("192.0.2.0/30").await;
        let elapsed = start.elapsed();
        
        // Should complete within timeout + margin
        assert!(elapsed < Duration::from_secs(10));
        
        // Result should be ok (may or may not find devices depending on network)
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn should_handle_invalid_subnet() {
        let service = DiscoveryService::default();
        let result = service.discover("invalid").await;
        
        assert!(result.is_err());
    }
}
