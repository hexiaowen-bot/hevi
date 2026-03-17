use crate::device_info::DeviceInfo;
use crate::probe::PortProbe;
use cidr::Ipv4Cidr;
use std::net::Ipv4Addr;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tracing::{debug, warn};

/// Network scanner for discovering devices
#[derive(Debug, Clone)]
pub struct NetworkScanner {
    probe: PortProbe,
    concurrency: usize,
}

impl NetworkScanner {
    /// Create a new network scanner
    pub fn new(concurrency: usize) -> Self {
        Self {
            probe: PortProbe::new(),
            concurrency,
        }
    }

    /// Parse CIDR notation to get IP range
    pub fn parse_subnet(cidr_str: &str) -> Result<Vec<String>, String> {
        let cidr: Ipv4Cidr = cidr_str.parse()
            .map_err(|e| format!("Invalid CIDR: {}", e))?;
        
        let mut ips = Vec::new();
        let network_addr = u32::from(cidr.first_address());
        let broadcast_addr = u32::from(cidr.last_address());
        
        // Skip network and broadcast addresses
        for ip_int in (network_addr + 1)..broadcast_addr {
            let ip = Ipv4Addr::from(ip_int);
            ips.push(ip.to_string());
        }
        
        Ok(ips)
    }

    /// Scan a subnet for responsive devices
    pub async fn scan_subnet(
        &self,
        cidr_str: &str,
    ) -> Result<Vec<DeviceInfo>, String> {
        let ips = Self::parse_subnet(cidr_str)?;
        debug!("Scanning {} IPs in {}", ips.len(), cidr_str);
        
        let semaphore = Arc::new(Semaphore::new(self.concurrency));
        let probe = Arc::new(self.probe.clone());
        
        let mut tasks = Vec::new();
        
        for ip in ips {
            let permit = semaphore.clone().acquire_owned().await
                .map_err(|e| format!("Semaphore error: {}", e))?;
            let probe = probe.clone();
            
            let task = tokio::spawn(async move {
                let _permit = permit;
                
                if let Some(_port) = probe.probe_openfang_ports(&ip).await {
                    debug!("Found responsive device at {}", ip);
                    Some(DeviceInfo::new(ip))
                } else {
                    None
                }
            });
            
            tasks.push(task);
        }
        
        let mut devices = Vec::new();
        for task in tasks {
            match task.await {
                Ok(Some(device)) => devices.push(device),
                Ok(None) => {}
                Err(e) => warn!("Task failed: {}", e),
            }
        }
        
        debug!("Found {} responsive devices", devices.len());
        Ok(devices)
    }

    /// Get the configured concurrency limit
    pub fn concurrency(&self) -> usize {
        self.concurrency
    }
}

impl Default for NetworkScanner {
    fn default() -> Self {
        Self::new(50)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_parse_24_subnet() {
        let ips = NetworkScanner::parse_subnet("192.168.1.0/24").unwrap();
        assert_eq!(ips.len(), 254); // 256 - 2 (network and broadcast)
        assert_eq!(ips[0], "192.168.1.1");
        assert_eq!(ips[253], "192.168.1.254");
    }

    #[test]
    fn should_parse_30_subnet() {
        let ips = NetworkScanner::parse_subnet("192.168.1.0/30").unwrap();
        assert_eq!(ips.len(), 2); // 4 - 2 = 2 usable IPs
        assert!(ips.contains(&"192.168.1.1".to_string()));
        assert!(ips.contains(&"192.168.1.2".to_string()));
    }

    #[test]
    fn should_reject_invalid_cidr() {
        let result = NetworkScanner::parse_subnet("invalid");
        assert!(result.is_err());
    }

    #[test]
    fn should_create_scanner_with_concurrency() {
        let scanner = NetworkScanner::new(100);
        assert_eq!(scanner.concurrency(), 100);
    }

    #[test]
    fn should_have_default_concurrency() {
        let scanner: NetworkScanner = Default::default();
        assert_eq!(scanner.concurrency(), 50);
    }
}
