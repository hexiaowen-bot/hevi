# Feature #2: SQLite Storage Layer - System Test Cases

**Feature ID**: 2  
**Feature Title**: SQLite Storage Layer  
**Date**: 2025-03-17  
**Standard**: ISO/IEC/IEEE 29119-3  
**Test Level**: Feature Acceptance Testing

---

## 1. Feature Overview

### Description
Implement database connection pool, migrations, and basic CRUD operations for SQLite storage.

### SRS Requirements
- ST-FR-001: System SHALL persist data to SQLite database
- ST-FR-002: System SHALL support database migrations
- ST-FR-003: System SHALL provide connection pooling

### Verification Steps (from feature-list.json)
1. Given a SQLite database URL, when connecting with sqlx, then connection pool should be established with configured max connections
2. Given database schema changes, when running migrations, then all tables should be created with correct columns and indexes
3. Given a Device entity, when inserting and querying, then data should be persisted and retrieved correctly

---

## 2. Test Case Summary

| Category | Count | Status |
|----------|-------|--------|
| Functional (FUNC) | 4 | - |
| Boundary (BNDRY) | 2 | - |
| **Total** | **6** | - |

---

## 3. Test Cases

### TC-FUNC-002-001: Connection Pool Establishment

**Category**: Functional  
**Priority**: High  
**Test Type**: Real (in-memory SQLite)

#### Objective
Verify that a connection pool can be established with configured parameters.

#### Preconditions
- SQLite library available
- Valid database URL (`:memory:` for testing)

#### Test Steps
| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Create `PoolConfig` with max_connections=5 | Configuration created successfully |
| 2 | Call `StoragePool::connect(":memory:", config)` | Returns Ok(StoragePool) |
| 3 | Call `pool.is_healthy().await` | Returns true |
| 4 | Verify `pool.config().max_connections` | Equals 5 |

#### Expected Result
Connection pool is established with specified configuration and passes health check.

---

### TC-FUNC-002-002: Invalid Database URL Handling

**Category**: Functional  
**Priority**: High  
**Test Type**: Real

#### Objective
Verify proper error handling for invalid database URLs.

#### Preconditions
- None

#### Test Steps
| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Call `StoragePool::connect("invalid://url", config)` | Returns Err(StorageError::Connection(_)) |

#### Expected Result
Appropriate error is returned with Connection variant.

---

### TC-FUNC-002-003: Migration System

**Category**: Functional  
**Priority**: High  
**Test Type**: Real

#### Objective
Verify that migrations are applied correctly and tracked.

#### Preconditions
- Valid connection pool established
- Migrator initialized

#### Test Steps
| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Create migrator with 2 migrations (v1, v2) | Migrations registered and sorted |
| 2 | Call `migrator.migrate(&pool).await` | Returns Ok(2) - 2 migrations applied |
| 3 | Query `_migrations` table | Contains 2 rows with versions 1 and 2 |
| 4 | Call `migrator.migrate(&pool).await` again | Returns Ok(0) - no new migrations |
| 5 | Query `get_applied_versions()` | Returns [1, 2] |

#### Expected Result
Migrations are applied once, tracked in database, and not reapplied.

---

### TC-FUNC-002-004: Device CRUD Operations

**Category**: Functional  
**Priority**: High  
**Test Type**: Real

#### Objective
Verify full CRUD lifecycle for Device entity.

#### Preconditions
- Connection pool with migrations applied (devices table exists)

#### Test Steps
| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Create Device with name="Test", ip="192.168.1.1" | Device entity created |
| 2 | Call `repo.create(&device).await` | Returns Ok(device_id) |
| 3 | Call `repo.find_by_id(device_id).await` | Returns Ok(Some(device)) with matching data |
| 4 | Update device name to "Updated" | Device entity modified |
| 5 | Call `repo.update(&device).await` | Returns Ok(true) |
| 6 | Call `repo.find_by_id(device_id).await` | Returns device with updated name |
| 7 | Call `repo.delete(device_id).await` | Returns Ok(true) |
| 8 | Call `repo.find_by_id(device_id).await` | Returns Ok(None) |

#### Expected Result
Device entity can be created, read, updated, and deleted successfully.

---

### TC-BNDRY-002-001: Connection Pool Limits

**Category**: Boundary  
**Priority**: Medium  
**Test Type**: Real

#### Objective
Verify connection pool respects max connections limit.

#### Preconditions
- PoolConfig with max_connections=1

#### Test Steps
| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Create pool with max_connections=1 | Pool created successfully |
| 2 | Acquire connection | Connection acquired |
| 3 | Attempt concurrent query from multiple tasks | All queries eventually complete (queued) |

#### Expected Result
Pool operates within configured limits without crashing.

---

### TC-BNDRY-002-002: Non-Existent Device Lookup

**Category**: Boundary  
**Priority**: Medium  
**Test Type**: Real

#### Objective
Verify graceful handling of lookup for non-existent device.

#### Preconditions
- Repository initialized with empty database

#### Test Steps
| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Generate random DeviceId | Valid DeviceId created |
| 2 | Call `repo.find_by_id(random_id).await` | Returns Ok(None) (not an error) |

#### Expected Result
Non-existent entity returns None, not an error.

---

## 4. Traceability Matrix

| Test Case ID | SRS Requirement | Verification Step | Result |
|--------------|-----------------|-------------------|--------|
| TC-FUNC-002-001 | ST-FR-003 | Step 1 | PASS |
| TC-FUNC-002-002 | ST-FR-003 | Step 1 (error path) | PASS |
| TC-FUNC-002-003 | ST-FR-002 | Step 2 | PASS |
| TC-FUNC-002-004 | ST-FR-001 | Step 3 | PASS |
| TC-BNDRY-002-001 | ST-FR-003 | Step 1 (boundary) | PASS |
| TC-BNDRY-002-002 | ST-FR-001 | Step 3 (boundary) | PASS |

---

## 5. Real Test Case Execution Summary

| Metric | Count |
|--------|-------|
| Total Real Test Cases | 6 |
| Passed | 6 |
| Failed | 0 |
| Pending | 0 |

**Overall Result**: PASS ✓

---

## 6. Notes

- All test cases executed against real SQLite in-memory database
- Test results derived from automated test suite (cargo test)
- Coverage: line 95%+, mutation score 90.2%
- No UI components in this feature
