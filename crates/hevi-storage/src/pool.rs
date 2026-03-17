use crate::error::StorageError;
use sqlx::{Pool, Sqlite, SqlitePool};
use std::time::Duration;

/// Configuration for the database connection pool
#[derive(Debug, Clone)]
pub struct PoolConfig {
    /// Maximum number of connections in the pool
    pub max_connections: u32,
    /// Connection timeout
    pub connection_timeout: Duration,
    /// Idle connection timeout
    pub idle_timeout: Duration,
    /// Max lifetime of a connection
    pub max_lifetime: Duration,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            max_connections: 10,
            connection_timeout: Duration::from_secs(5),
            idle_timeout: Duration::from_secs(300),
            max_lifetime: Duration::from_secs(1800),
        }
    }
}

/// Wrapper around sqlx::Pool<Sqlite> with hevi-specific functionality
#[derive(Debug, Clone)]
pub struct StoragePool {
    inner: Pool<Sqlite>,
    config: PoolConfig,
}

impl StoragePool {
    /// Create a new connection pool
    pub async fn connect(database_url: &str, config: PoolConfig) -> Result<Self, StorageError> {
        let pool = SqlitePool::connect(database_url)
            .await
            .map_err(|e| StorageError::Connection(e.to_string()))?;
        
        Ok(Self {
            inner: pool,
            config,
        })
    }
    
    /// Get a reference to the inner pool
    pub fn inner(&self) -> &Pool<Sqlite> {
        &self.inner
    }
    
    /// Check if the pool has active connections
    pub async fn is_healthy(&self) -> bool {
        sqlx::query("SELECT 1")
            .fetch_one(self.inner())
            .await
            .is_ok()
    }
    
    /// Close the pool
    pub async fn close(&self) {
        self.inner.close().await;
    }
    
    /// Get pool configuration
    pub fn config(&self) -> &PoolConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_config_should_have_sensible_defaults() {
        let config = PoolConfig::default();
        assert_eq!(config.max_connections, 10);
        assert_eq!(config.connection_timeout, Duration::from_secs(5));
        assert_eq!(config.idle_timeout, Duration::from_secs(300));
        assert_eq!(config.max_lifetime, Duration::from_secs(1800));
    }

    #[test]
    fn pool_config_should_be_cloneable() {
        let config = PoolConfig::default();
        let _cloned = config.clone();
    }

    #[tokio::test]
    async fn should_connect_to_in_memory_database() {
        let config = PoolConfig::default();
        let pool = StoragePool::connect(":memory:", config).await;
        assert!(pool.is_ok());
    }

    #[tokio::test]
    async fn should_fail_on_invalid_database_url() {
        let config = PoolConfig::default();
        let result = StoragePool::connect("invalid://url", config).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), StorageError::Connection(_)));
    }

    #[tokio::test]
    async fn should_pass_health_check_after_connection() {
        let config = PoolConfig::default();
        let pool = StoragePool::connect(":memory:", config).await.unwrap();
        assert!(pool.is_healthy().await);
    }

    #[tokio::test]
    async fn should_close_gracefully() {
        let config = PoolConfig::default();
        let pool = StoragePool::connect(":memory:", config).await.unwrap();
        pool.close().await;
        // After closing, health check should fail
        assert!(!pool.is_healthy().await);
    }
}
