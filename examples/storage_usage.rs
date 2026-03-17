//! Example: SQLite Storage Layer Usage
//!
//! This example demonstrates:
//! - Creating a connection pool
//! - Running database migrations
//! - Performing CRUD operations on Device entities

use hevi_core::types::DeviceId;
use hevi_storage::{
    Device, DeviceRepository, DeviceStatus, Migration, Migrator, PoolConfig,
    SqliteDeviceRepository, StoragePool,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Create a connection pool
    println!("Creating connection pool...");
    let config = PoolConfig::default();
    let pool = StoragePool::connect("sqlite://data/hevi.db", config).await?;

    // Verify connection
    if pool.is_healthy().await {
        println!("✓ Database connection established");
    }

    // 2. Run migrations
    println!("\nRunning migrations...");
    let mut migrator = Migrator::new();

    // Add device table migration
    migrator.add_migration(Migration::new(
        1,
        "Create devices table",
        r#"CREATE TABLE IF NOT EXISTS devices (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            ip_address TEXT NOT NULL,
            model TEXT NOT NULL,
            firmware_version TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'unknown',
            last_seen TIMESTAMP NOT NULL,
            created_at TIMESTAMP NOT NULL,
            updated_at TIMESTAMP NOT NULL
        )"#,
    ));

    let applied = migrator.migrate(&pool).await?;
    println!("✓ Applied {} migrations", applied);

    // 3. Create repository
    let repo = SqliteDeviceRepository::new(pool.clone());

    // 4. Create a device
    println!("\nCreating device...");
    let device_id = DeviceId::new();
    let device = Device::new(
        device_id,
        "Living Room Camera",
        "192.168.1.100",
        "T10",
    );

    let id = repo.create(&device).await?;
    println!("✓ Created device with ID: {}", id);

    // 5. Query the device
    println!("\nQuerying device...");
    let found = repo.find_by_id(device_id).await?;
    if let Some(device) = found {
        println!("✓ Found device: {}", device.name);
        println!("  - IP: {}", device.ip_address);
        println!("  - Model: {}", device.model);
        println!("  - Status: {:?}", device.status);
    }

    // 6. Update device status
    println!("\nUpdating device status...");
    repo.update_status(device_id, DeviceStatus::Online).await?;
    println!("✓ Device status updated to Online");

    // 7. List all devices
    println!("\nListing all devices...");
    let devices = repo.find_all().await?;
    println!("✓ Total devices: {}", devices.len());
    for device in devices {
        println!("  - {} ({:?})", device.name, device.status);
    }

    // 8. Cleanup (optional)
    println!("\nCleaning up...");
    repo.delete(device_id).await?;
    println!("✓ Device deleted");

    pool.close().await;
    println!("\nDone!");

    Ok(())
}
