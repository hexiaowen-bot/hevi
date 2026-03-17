use crate::connection::{SshConnection, SshCredentials};
use crate::error::SshError;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// SSH connection pool configuration
#[derive(Debug, Clone)]
pub struct PoolConfig {
    pub max_size: usize,
    pub idle_timeout: Duration,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            max_size: 100,
            idle_timeout: Duration::from_secs(300),
        }
    }
}

/// SSH connection pool
#[derive(Debug)]
pub struct SshConnectionPool {
    config: PoolConfig,
    connections: Arc<RwLock<HashMap<String, SshConnection>>>,
}

impl SshConnectionPool {
    pub fn new(config: PoolConfig) -> Self {
        Self {
            config,
            connections: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get or create a connection
    pub async fn get_connection(
        &self,
        ip_address: &str,
        credentials: &SshCredentials,
    ) -> Result<SshConnection, SshError> {
        let mut connections = self.connections.write().await;

        // Check if we have an existing connection
        if let Some(conn) = connections.get_mut(ip_address) {
            if !conn.is_idle_longer_than(self.config.idle_timeout) {
                debug!("Reusing existing connection for {}", ip_address);
                conn.update_last_used();
                return Ok(SshConnection::new(
                    ip_address.to_string(),
                    credentials.clone(),
                ));
            }
        }

        // Check pool size limit
        if connections.len() >= self.config.max_size && !connections.contains_key(ip_address) {
            warn!("Connection pool exhausted (max: {})", self.config.max_size);
            return Err(SshError::PoolExhausted);
        }

        // Create new connection
        info!("Creating new connection to {}", ip_address);
        let conn = SshConnection::new(ip_address.to_string(), credentials.clone());
        connections.insert(ip_address.to_string(), conn);

        Ok(SshConnection::new(
            ip_address.to_string(),
            credentials.clone(),
        ))
    }

    /// Close and remove a connection
    pub async fn close_connection(&self, ip_address: &str) {
        let mut connections = self.connections.write().await;
        if connections.remove(ip_address).is_some() {
            debug!("Closed connection to {}", ip_address);
        }
    }

    /// Clean up idle connections
    pub async fn cleanup_idle(&self) -> usize {
        let mut connections = self.connections.write().await;
        let before = connections.len();
        
        connections.retain(|ip, conn| {
            let keep = !conn.is_idle_longer_than(self.config.idle_timeout);
            if !keep {
                debug!("Removing idle connection to {}", ip);
            }
            keep
        });
        
        before - connections.len()
    }

    /// Get current pool size
    pub async fn size(&self) -> usize {
        let connections = self.connections.read().await;
        connections.len()
    }

    /// Get pool configuration
    pub fn config(&self) -> &PoolConfig {
        &self.config
    }
}

impl Default for SshConnectionPool {
    fn default() -> Self {
        Self::new(PoolConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_pool_with_defaults() {
        let pool = SshConnectionPool::default();
        assert_eq!(pool.config.max_size, 100);
        assert_eq!(pool.config.idle_timeout, Duration::from_secs(300));
    }

    #[test]
    fn should_create_pool_with_custom_config() {
        let config = PoolConfig {
            max_size: 50,
            idle_timeout: Duration::from_secs(60),
        };
        let pool = SshConnectionPool::new(config);
        assert_eq!(pool.config.max_size, 50);
        assert_eq!(pool.config.idle_timeout, Duration::from_secs(60));
    }

    #[tokio::test]
    async fn should_track_pool_size() {
        let pool = SshConnectionPool::default();
        assert_eq!(pool.size().await, 0);
    }
}
