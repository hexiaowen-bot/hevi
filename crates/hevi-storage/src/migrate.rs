use crate::error::StorageError;
use crate::pool::StoragePool;
use sqlx::{Executor, Row};

/// Represents a single database migration
#[derive(Debug, Clone)]
pub struct Migration {
    pub version: i64,
    pub description: String,
    pub sql: String,
}

impl Migration {
    pub fn new(version: i64, description: &str, sql: &str) -> Self {
        Self {
            version,
            description: description.to_string(),
            sql: sql.to_string(),
        }
    }
}

/// Manages database migrations
#[derive(Debug)]
pub struct Migrator {
    migrations: Vec<Migration>,
}

impl Migrator {
    pub fn new() -> Self {
        Self {
            migrations: Vec::new(),
        }
    }
    
    /// Add a migration
    pub fn add_migration(&mut self, migration: Migration) {
        self.migrations.push(migration);
        // Sort by version
        self.migrations.sort_by_key(|m| m.version);
    }
    
    /// Get all registered migrations
    pub fn migrations(&self) -> &[Migration] {
        &self.migrations
    }
    
    /// Initialize migration tracking table
    pub async fn init(&self, pool: &StoragePool) -> Result<(), StorageError> {
        let sql = r#"
            CREATE TABLE IF NOT EXISTS _migrations (
                version INTEGER PRIMARY KEY,
                description TEXT NOT NULL,
                applied_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
        "#;
        
        pool.inner()
            .execute(sql)
            .await
            .map_err(|e| StorageError::Migration(e.to_string()))?;
        
        Ok(())
    }
    
    /// Get list of already applied migration versions
    pub async fn get_applied_versions(&self,
        pool: &StoragePool
    ) -> Result<Vec<i64>, StorageError> {
        let rows = sqlx::query("SELECT version FROM _migrations ORDER BY version")
            .fetch_all(pool.inner())
            .await
            .map_err(|e| StorageError::Query(e.to_string()))?;
        
        let versions: Vec<i64> = rows.iter()
            .map(|r| r.get::<i64, _>("version"))
            .collect();
        
        Ok(versions)
    }
    
    /// Run all pending migrations
    pub async fn migrate(&self, pool: &StoragePool) -> Result<u32, StorageError> {
        // Initialize tracking table
        self.init(pool).await?;
        
        // Get already applied versions
        let applied = self.get_applied_versions(pool).await?;
        let applied_set: std::collections::HashSet<_> = applied.iter().cloned().collect();
        
        let mut count = 0u32;
        
        // Apply pending migrations
        for migration in &self.migrations {
            if !applied_set.contains(&migration.version) {
                // Apply migration in a transaction
                let mut tx = pool.inner()
                    .begin()
                    .await
                    .map_err(|e| StorageError::Migration(e.to_string()))?;
                
                // Execute migration SQL
                tx.execute(migration.sql.as_str())
                    .await
                    .map_err(|e| StorageError::Migration(format!(
                        "Migration {} failed: {}",
                        migration.version, e
                    )))?;
                
                // Record migration
                sqlx::query("INSERT INTO _migrations (version, description) VALUES (?, ?)")
                    .bind(migration.version)
                    .bind(&migration.description)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| StorageError::Migration(e.to_string()))?;
                
                tx.commit()
                    .await
                    .map_err(|e| StorageError::Migration(e.to_string()))?;
                
                count += 1;
            }
        }
        
        Ok(count)
    }
}

impl Default for Migrator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pool::PoolConfig;

    #[test]
    fn should_create_migration() {
        let m = Migration::new(1, "Create users table", "CREATE TABLE users (id INTEGER)");
        assert_eq!(m.version, 1);
        assert_eq!(m.description, "Create users table");
        assert_eq!(m.sql, "CREATE TABLE users (id INTEGER)");
    }

    #[test]
    fn should_add_and_sort_migrations() {
        let mut migrator = Migrator::new();
        migrator.add_migration(Migration::new(3, "Third", ""));
        migrator.add_migration(Migration::new(1, "First", ""));
        migrator.add_migration(Migration::new(2, "Second", ""));
        
        let versions: Vec<i64> = migrator.migrations()
            .iter()
            .map(|m| m.version)
            .collect();
        assert_eq!(versions, vec![1, 2, 3]);
    }

    #[tokio::test]
    async fn should_initialize_migration_table() {
        let pool = StoragePool::connect(":memory:", PoolConfig::default()).await.unwrap();
        let migrator = Migrator::new();
        
        let result = migrator.init(&pool).await;
        assert!(result.is_ok());
        
        // Verify table exists
        let row = sqlx::query(
            "SELECT name FROM sqlite_master WHERE type='table' AND name='_migrations'"
        )
        .fetch_one(pool.inner())
        .await;
        assert!(row.is_ok());
    }

    #[tokio::test]
    async fn should_apply_migrations() {
        let pool = StoragePool::connect(":memory:", PoolConfig::default()).await.unwrap();
        let mut migrator = Migrator::new();
        
        migrator.add_migration(Migration::new(
            1,
            "Create test table",
            "CREATE TABLE test (id INTEGER PRIMARY KEY, name TEXT)"
        ));
        
        let count = migrator.migrate(&pool).await.unwrap();
        assert_eq!(count, 1);
        
        // Verify table was created
        let row = sqlx::query(
            "SELECT name FROM sqlite_master WHERE type='table' AND name='test'"
        )
        .fetch_one(pool.inner())
        .await;
        assert!(row.is_ok());
    }

    #[tokio::test]
    async fn should_not_reapply_existing_migrations() {
        let pool = StoragePool::connect(":memory:", PoolConfig::default()).await.unwrap();
        let mut migrator = Migrator::new();
        
        migrator.add_migration(Migration::new(1, "First", "CREATE TABLE t1 (id INTEGER)"));
        
        // First migration
        let count1 = migrator.migrate(&pool).await.unwrap();
        assert_eq!(count1, 1);
        
        // Second migration should apply nothing
        let count2 = migrator.migrate(&pool).await.unwrap();
        assert_eq!(count2, 0);
    }

    #[tokio::test]
    async fn should_track_applied_versions() {
        let pool = StoragePool::connect(":memory:", PoolConfig::default()).await.unwrap();
        let mut migrator = Migrator::new();
        
        migrator.add_migration(Migration::new(1, "First", ""));
        migrator.add_migration(Migration::new(2, "Second", ""));
        
        migrator.migrate(&pool).await.unwrap();
        
        let versions = migrator.get_applied_versions(&pool).await.unwrap();
        assert_eq!(versions, vec![1, 2]);
    }
}
