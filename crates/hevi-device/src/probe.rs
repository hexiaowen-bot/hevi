use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;

/// Port probe for checking device connectivity
#[derive(Debug, Clone)]
pub struct PortProbe;

impl PortProbe {
    /// Create a new port probe
    pub fn new() -> Self {
        Self
    }

    /// Probe a specific port on an IP address
    /// Returns true if the port is open, false otherwise
    pub async fn probe_port(
        &self,
        ip: &str,
        port: u16,
    ) -> bool {
        let addr = format!("{}:{}", ip, port);
        
        match addr.parse::<SocketAddr>() {
            Ok(socket_addr) => {
                let result = timeout(
                    Duration::from_secs(2),
                    TcpStream::connect(socket_addr)
                ).await;
                
                matches!(result, Ok(Ok(_)))
            }
            Err(_) => false,
        }
    }

    /// Probe common OpenFang ports (80, 22)
    /// Returns the first open port, or None if neither is open
    pub async fn probe_openfang_ports(
        &self,
        ip: &str,
    ) -> Option<u16> {
        let ports = [80u16, 22u16];
        
        for port in ports {
            if self.probe_port(ip, port).await {
                return Some(port);
            }
        }
        
        None
    }
}

impl Default for PortProbe {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn should_detect_closed_port() {
        let probe = PortProbe::new();
        // Use a port that's likely closed
        let is_open = probe.probe_port("127.0.0.1", 59999).await;
        assert!(!is_open);
    }

    #[tokio::test]
    #[ignore = "Requires network isolation - may have false negatives in CI"]
    async fn probe_should_timeout_on_nonexistent_host() {
        let probe = PortProbe::new();
        let start = std::time::Instant::now();
        let is_open = probe.probe_port("192.0.2.1", 80).await;
        let elapsed = start.elapsed();
        
        assert!(!is_open);
        assert!(elapsed < Duration::from_secs(3));
    }

    #[tokio::test]
    #[ignore = "Requires network isolation - may have false negatives in CI"]
    async fn probe_openfang_ports_should_return_none_for_no_response() {
        let probe = PortProbe::new();
        let port = probe.probe_openfang_ports("192.0.2.1").await;
        assert!(port.is_none());
    }
}
