use async_trait::async_trait;
use crate::entity::device::{Device, DeviceStatus};
use crate::error::StorageError;
use crate::pool::StoragePool;
use hevi_core::types::DeviceId;

/// Repository trait for device operations
#[async_trait]
pub trait DeviceRepository: Send + Sync {
    /// Create a new device
    async fn create(&self, device: &Device
    ) -> Result<DeviceId, StorageError>;
    
    /// Find device by ID
    async fn find_by_id(&self, id: DeviceId
    ) -> Result<Option<Device>, StorageError>;
    
    /// Find all devices
    async fn find_all(&self) -> Result<Vec<Device>, StorageError>;
    
    /// Update device
    async fn update(&self, device: &Device) -> Result<bool, StorageError>;
    
    /// Delete device by ID
    async fn delete(&self, id: DeviceId) -> Result<bool, StorageError>;
    
    /// Update device status
    async fn update_status(
        &self,
        id: DeviceId,
        status: DeviceStatus
    ) -> Result<bool, StorageError>;
    
    /// Find devices by status
    async fn find_by_status(
        &self,
        status: DeviceStatus
    ) -> Result<Vec<Device>, StorageError>;
}

/// SQLite implementation of DeviceRepository
#[derive(Debug, Clone)]
pub struct SqliteDeviceRepository {
    pool: StoragePool,
}

impl SqliteDeviceRepository {
    /// Create new repository instance
    pub fn new(pool: StoragePool) -> Self {
        Self { pool }
    }
    
    /// Get the underlying pool
    pub fn pool(&self) -> &StoragePool {
        &self.pool
    }
}

#[async_trait]
impl DeviceRepository for SqliteDeviceRepository {
    async fn create(&self, device: &Device
    ) -> Result<DeviceId, StorageError> {
        sqlx::query(
            r#"INSERT INTO devices 
               (id, name, ip_address, model, firmware_version, status, last_seen, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"#
        )
        .bind(&device.id)
        .bind(&device.name)
        .bind(&device.ip_address)
        .bind(&device.model)
        .bind(&device.firmware_version)
        .bind(device.status)
        .bind(device.last_seen)
        .bind(device.created_at)
        .bind(device.updated_at)
        .execute(self.pool.inner())
        .await
        .map_err(|e| StorageError::Query(e.to_string()))?;
        
        Ok(device.device_id())
    }
    
    async fn find_by_id(
        &self, id: DeviceId
    ) -> Result<Option<Device>, StorageError> {
        let device: Option<Device> = sqlx::query_as::<_, Device>(
            "SELECT * FROM devices WHERE id = ?"
        )
        .bind(id.to_string())
        .fetch_optional(self.pool.inner())
        .await
        .map_err(|e| StorageError::Query(e.to_string()))?;
        
        Ok(device)
    }
    
    async fn find_all(&self) -> Result<Vec<Device>, StorageError> {
        let devices: Vec<Device> = sqlx::query_as::<_, Device>(
            "SELECT * FROM devices ORDER BY created_at DESC"
        )
        .fetch_all(self.pool.inner())
        .await
        .map_err(|e| StorageError::Query(e.to_string()))?;
        
        Ok(devices)
    }
    
    async fn update(&self, device: &Device) -> Result<bool, StorageError> {
        let result = sqlx::query(
            r#"UPDATE devices SET
               name = ?, ip_address = ?, model = ?, firmware_version = ?,
               status = ?, last_seen = ?, updated_at = ?
               WHERE id = ?"#
        )
        .bind(&device.name)
        .bind(&device.ip_address)
        .bind(&device.model)
        .bind(&device.firmware_version)
        .bind(device.status)
        .bind(device.last_seen)
        .bind(device.updated_at)
        .bind(&device.id)
        .execute(self.pool.inner())
        .await
        .map_err(|e| StorageError::Query(e.to_string()))?;
        
        Ok(result.rows_affected() > 0)
    }
    
    async fn delete(&self, id: DeviceId) -> Result<bool, StorageError> {
        let result = sqlx::query("DELETE FROM devices WHERE id = ?")
            .bind(id.to_string())
            .execute(self.pool.inner())
            .await
            .map_err(|e| StorageError::Query(e.to_string()))?;
        
        Ok(result.rows_affected() > 0)
    }
    
    async fn update_status(
        &self,
        id: DeviceId,
        status: DeviceStatus
    ) -> Result<bool, StorageError> {
        let now = chrono::Utc::now();
        let result = sqlx::query(
            "UPDATE devices SET status = ?, updated_at = ?, last_seen = ? WHERE id = ?"
        )
        .bind(status)
        .bind(now)
        .bind(now)
        .bind(id.to_string())
        .execute(self.pool.inner())
        .await
        .map_err(|e| StorageError::Query(e.to_string()))?;
        
        Ok(result.rows_affected() > 0)
    }
    
    async fn find_by_status(
        &self,
        status: DeviceStatus
    ) -> Result<Vec<Device>, StorageError> {
        let devices: Vec<Device> = sqlx::query_as::<_, Device>(
            "SELECT * FROM devices WHERE status = ? ORDER BY created_at DESC"
        )
        .bind(status)
        .fetch_all(self.pool.inner())
        .await
        .map_err(|e| StorageError::Query(e.to_string()))?;
        
        Ok(devices)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migrate::{Migration, Migrator};
    use crate::pool::{PoolConfig, StoragePool};

    async fn setup_test_db() -> (StoragePool, SqliteDeviceRepository) {
        let pool = StoragePool::connect(":memory:", PoolConfig::default()).await.unwrap();
        
        // Apply migrations
        let mut migrator = Migrator::new();
        migrator.add_migration(Migration::new(
            1,
            "Create devices table",
            r#"CREATE TABLE devices (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                ip_address TEXT NOT NULL,
                model TEXT NOT NULL,
                firmware_version TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT 'unknown',
                last_seen TIMESTAMP NOT NULL,
                created_at TIMESTAMP NOT NULL,
                updated_at TIMESTAMP NOT NULL
            )"#
        ));
        migrator.migrate(&pool).await.unwrap();
        
        let repo = SqliteDeviceRepository::new(pool.clone());
        (pool, repo)
    }

    #[tokio::test]
    async fn should_create_device() {
        let (_pool, repo) = setup_test_db().await;
        let device = Device::new(DeviceId::new(), "Test", "192.168.1.1", "T10");
        
        let id = repo.create(&device).await.unwrap();
        assert_eq!(id, device.device_id());
    }

    #[tokio::test]
    async fn should_find_device_by_id() {
        let (_pool, repo) = setup_test_db().await;
        let device = Device::new(DeviceId::new(), "Test", "192.168.1.1", "T10");
        let id = device.device_id();
        
        repo.create(&device).await.unwrap();
        
        let found = repo.find_by_id(id).await.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "Test");
    }

    #[tokio::test]
    async fn should_return_none_for_missing_device() {
        let (_pool, repo) = setup_test_db().await;
        
        let found = repo.find_by_id(DeviceId::new()).await.unwrap();
        assert!(found.is_none());
    }

    #[tokio::test]
    async fn should_find_all_devices() {
        let (_pool, repo) = setup_test_db().await;
        
        let device1 = Device::new(DeviceId::new(), "Device 1", "192.168.1.1", "T10");
        let device2 = Device::new(DeviceId::new(), "Device 2", "192.168.1.2", "T10");
        
        repo.create(&device1).await.unwrap();
        repo.create(&device2).await.unwrap();
        
        let all = repo.find_all().await.unwrap();
        assert_eq!(all.len(), 2);
    }

    #[tokio::test]
    async fn should_update_device() {
        let (_pool, repo) = setup_test_db().await;
        let mut device = Device::new(DeviceId::new(), "Original", "192.168.1.1", "T10");
        repo.create(&device).await.unwrap();
        
        device.name = "Updated".to_string();
        let updated = repo.update(&device).await.unwrap();
        
        assert!(updated);
        let found = repo.find_by_id(device.device_id()).await.unwrap().unwrap();
        assert_eq!(found.name, "Updated");
    }

    #[tokio::test]
    async fn should_delete_device() {
        let (_pool, repo) = setup_test_db().await;
        let device = Device::new(DeviceId::new(), "To Delete", "192.168.1.1", "T10");
        let id = device.device_id();
        
        repo.create(&device).await.unwrap();
        let deleted = repo.delete(id).await.unwrap();
        
        assert!(deleted);
        assert!(repo.find_by_id(id).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn should_update_status() {
        let (_pool, repo) = setup_test_db().await;
        let device = Device::new(DeviceId::new(), "Test", "192.168.1.1", "T10");
        let id = device.device_id();
        
        repo.create(&device).await.unwrap();
        let updated = repo.update_status(id, DeviceStatus::Online).await.unwrap();
        
        assert!(updated);
        let found = repo.find_by_id(id).await.unwrap().unwrap();
        assert_eq!(found.status, DeviceStatus::Online);
    }

    #[tokio::test]
    async fn should_find_by_status() {
        let (_pool, repo) = setup_test_db().await;
        
        let mut device1 = Device::new(DeviceId::new(), "Online", "192.168.1.1", "T10");
        device1.set_status(DeviceStatus::Online);
        let device2 = Device::new(DeviceId::new(), "Offline", "192.168.1.2", "T10");
        
        repo.create(&device1).await.unwrap();
        repo.create(&device2).await.unwrap();
        
        let online = repo.find_by_status(DeviceStatus::Online).await.unwrap();
        assert_eq!(online.len(), 1);
        assert_eq!(online[0].name, "Online");
    }
}
