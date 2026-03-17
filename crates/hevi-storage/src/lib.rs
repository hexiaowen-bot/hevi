//! hevi-storage - SQLite storage layer for hevi
//!
//! Provides database connection pooling, migrations, and CRUD operations
//! for device and task entities.

pub mod entity;
pub mod error;
pub mod migrate;
pub mod pool;
pub mod repository;

pub use entity::device::{Device, DeviceStatus};
pub use error::StorageError;
pub use migrate::{Migration, Migrator};
pub use pool::{PoolConfig, StoragePool};
pub use repository::device::{DeviceRepository, SqliteDeviceRepository};
