# Feature #2: SQLite Storage Layer - Implementation Plan

**Date**: 2025-03-17  
**Feature ID**: 2  
**Category**: storage  
**Priority**: high  
**Status**: In Progress  
**Dependencies**: [1] ✓

## Overview

实现 SQLite 存储层，包括数据库连接池、迁移系统和基本 CRUD 操作。这是 hevi-storage crate 的基础实现，为其他模块提供数据持久化能力。

## Verification Steps (from feature-list.json)

1. **Connection Pool**: Given a SQLite database URL, when connecting with sqlx, then connection pool should be established with configured max connections
2. **Migrations**: Given database schema changes, when running migrations, then all tables should be created with correct columns and indexes
3. **CRUD Operations**: Given a Device entity, when inserting and querying, then data should be persisted and retrieved correctly

## Architecture

### Crate Structure
```
crates/hevi-storage/
├── Cargo.toml
├── src/
│   ├── lib.rs          # 模块导出
│   ├── pool.rs         # 连接池管理
│   ├── migrate.rs      # 迁移系统
│   ├── entity/         # 实体定义
│   │   ├── mod.rs
│   │   └── device.rs   # Device 实体
│   └── repository/     # 仓储模式
│       ├── mod.rs
│       └── device.rs   # Device 仓储
└── migrations/         # SQL 迁移文件
    ├── 001_initial.sql
    └── 002_indexes.sql
```

### Dependencies
- `sqlx` - 异步 SQL 框架，支持编译期检查
- `tokio` - 异步运行时
- `uuid` - UUID 支持
- `chrono` - 日期时间处理
- `serde` - 序列化
- `thiserror` - 错误定义
- `tracing` - 日志追踪

## Implementation Tasks

### Task 1: Crate Setup
- [ ] Create `crates/hevi-storage/Cargo.toml`
- [ ] Add `hevi-storage` to workspace `Cargo.toml`
- [ ] Setup basic `src/lib.rs` with module structure

### Task 2: Storage Error Types
- [ ] Define `StorageError` enum in `src/error.rs`
- [ ] Implement conversion from `sqlx::Error`
- [ ] Add tests for error types

### Task 3: Connection Pool
- [ ] Define `PoolConfig` struct (max_connections, timeout, etc.)
- [ ] Implement `StoragePool` wrapper around `sqlx::Pool<Sqlite>`
- [ ] Implement `connect(url: &str, config: PoolConfig)` constructor
- [ ] Add connection health check method
- [ ] Add tests for pool creation and configuration

### Task 4: Migration System
- [ ] Define `Migration` struct (version, description, sql)
- [ ] Create `Migrator` to track and apply migrations
- [ ] Implement migration table creation (`_migrations`)
- [ ] Implement migration discovery and execution
- [ ] Add tests for migration system

### Task 5: Initial Schema Migration
- [ ] Create `migrations/001_initial.sql`
  - `_migrations` table (跟踪已应用的迁移)
  - `devices` table (设备存储)
- [ ] Create `migrations/002_indexes.sql`
  - 为 devices 表添加索引

### Task 6: Device Entity
- [ ] Define `Device` struct with fields:
  - `id: DeviceId`
  - `name: String`
  - `ip_address: String`
  - `model: String`
  - `firmware_version: String`
  - `status: DeviceStatus`
  - `last_seen: DateTime<Utc>`
  - `created_at: DateTime<Utc>`
  - `updated_at: DateTime<Utc>`
- [ ] Implement `FromRow` for Device

### Task 7: Device Repository
- [ ] Define `DeviceRepository` trait with methods:
  - `create(&self, device: &Device) -> Result<DeviceId>`
  - `find_by_id(&self, id: DeviceId) -> Result<Option<Device>>`
  - `find_all(&self) -> Result<Vec<Device>>`
  - `update(&self, device: &Device) -> Result<bool>`
  - `delete(&self, id: DeviceId) -> Result<bool>`
- [ ] Implement `SqliteDeviceRepository`
- [ ] Add comprehensive tests

### Task 8: Integration Test
- [ ] Create in-memory SQLite test helpers
- [ ] Test full CRUD workflow
- [ ] Verify connection pool behavior
- [ ] Verify migration application

## Test Strategy

### Unit Tests
- Error type conversions
- Pool configuration
- Migration parsing and ordering
- Repository CRUD operations (with mock pool)

### Integration Tests
- Database connection lifecycle
- Migration application flow
- Real SQLite CRUD operations
- Concurrent access (pool behavior)

### Coverage Targets
- Line coverage: ≥ 80%
- Branch coverage: ≥ 70%
- Mutation score: ≥ 70%

## Design Decisions

1. **sqlx vs rusqlite**: 选择 sqlx 因为它支持异步和编译期 SQL 检查
2. **Repository Pattern**: 使用仓储模式封装数据访问逻辑
3. **Migration System**: 简单的 SQL 文件 + 版本跟踪表
4. **连接池**: 使用 sqlx 内置的 Pool 实现

## Files to Create/Modify

### New Files
- `crates/hevi-storage/Cargo.toml`
- `crates/hevi-storage/src/lib.rs`
- `crates/hevi-storage/src/error.rs`
- `crates/hevi-storage/src/pool.rs`
- `crates/hevi-storage/src/migrate.rs`
- `crates/hevi-storage/src/entity/mod.rs`
- `crates/hevi-storage/src/entity/device.rs`
- `crates/hevi-storage/src/repository/mod.rs`
- `crates/hevi-storage/src/repository/device.rs`
- `crates/hevi-storage/migrations/001_initial.sql`
- `crates/hevi-storage/migrations/002_indexes.sql`

### Modified Files
- `Cargo.toml` (add workspace member)

## Acceptance Criteria

- [ ] All 3 verification steps pass
- [ ] Coverage gates met (line ≥80%, branch ≥70%)
- [ ] Mutation score ≥70%
- [ ] Clippy clean (no warnings)
- [ ] Documentation comments for public APIs
- [ ] Example code demonstrating usage
