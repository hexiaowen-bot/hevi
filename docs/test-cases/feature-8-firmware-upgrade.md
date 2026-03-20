# Feature 8: Firmware Upgrade - System Test Cases

## Document Header

| Field | Value |
|-------|-------|
| **Feature ID** | 8 |
| **Feature Title** | Firmware Upgrade |
| **Category** | device |
| **Description** | Download, verify, and install firmware updates with rollback support |
| **Priority** | medium |
| **Related Requirements** | DM-FR-004 (固件版本管理), TS-FR-006 (任务取消与回滚), SEC-NFR-003 (输入验证), REL-NFR-004 (任务可靠性) |
| **Verification Steps** | 1. Firmware file download and SHA256 verification<br>2. Upgrade progress reported at 10% intervals<br>3. Failed upgrade triggers automatic rollback |
| **Date** | 2025-03-20 |
| **Standard** | ISO/IEC/IEEE 29119-3:2021 |

---

## Test Case Summary

| Category | Count | Description |
|----------|-------|-------------|
| **FUNC (Functional)** | 4 | Happy path and error path test cases |
| **BNDRY (Boundary)** | 3 | Edge cases, limits, empty/max/zero values |
| **Total** | **7** | |

---

## Test Cases

### FUNC-001: Successful Firmware Download and Verification

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-008-001 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Successful Firmware Download and SHA256 Verification |
| **Related Requirement** | DM-FR-004, SEC-NFR-003 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- hevi server is running
- Device is online and connected
- Firmware file URL is accessible (HTTP/HTTPS)
- SHA256 checksum is pre-calculated and valid

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 上传固件元数据: `POST /api/v1/firmwares` with URL和SHA256 checksum | API返回201，firmware_id生成 |
| 2 | 触发下载: `POST /api/v1/firmwares/{id}/download` | 返回202，开始下载任务 |
| 3 | 查询下载进度 `GET /api/v1/firmwares/{id}` | 状态从"downloading" → "verifying" → "available" |
| 4 | 下载完成后验证 | status为"available"，download_path存在 |
| 5 | 验证SHA256校验 | 系统自动比对，无错误日志 |
| 6 | 尝试下载恶意修改的固件 (错误checksum) | 验证失败，状态变为"corrupted" |
| 7 | 检查审计日志 | 记录下载和验证事件 |

#### Postconditions
- Firmware is stored locally
- Checksum is verified
- Corrupted files are rejected

---

### FUNC-002: Firmware Upgrade with Progress Reporting

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-008-002 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Firmware Upgrade with 10% Progress Interval Reporting |
| **Related Requirement** | DM-FR-004, WV-FR-002 |
| **Related Verification Step** | verification_step_2 |

#### Preconditions
- Valid firmware is downloaded and available
- Device is online and has sufficient storage
- Upgrade task can be created
- WebSocket connection available for real-time updates

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 创建设备固件升级任务: `POST /api/v1/devices/{id}/upgrade` with firmware_id | 返回201，task_id和初始progress=0% |
| 2 | 建立WebSocket连接订阅进度更新 | 连接成功 |
| 3 | 开始升级并监控进度 | 收到WebSocket消息: {"progress": 0, "status": "starting"} |
| 4 | 记录每个10%进度点的时间戳 | 在0%, 10%, 20%, ..., 100%都收到更新 |
| 5 | 验证进度报告间隔 | 相邻进度报告间隔 ≈ 总升级时间/10 |
| 6 | 检查REST API进度端点 `GET /api/v1/tasks/{task_id}/progress` | 与WebSocket数据一致 |
| 7 | 升级完成后验证 | progress=100%，status="completed" |
| 8 | 查询设备固件版本 | firmware_version已更新为新版本 |

#### Postconditions
- Firmware upgrade completes successfully
- Progress is reported at ~10% intervals
- Device firmware version is updated

---

### FUNC-003: Failed Upgrade with Automatic Rollback

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-008-003 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Failed Upgrade with Automatic Rollback |
| **Related Requirement** | DM-FR-004, TS-FR-006, REL-NFR-004 |
| **Related Verification Step** | verification_step_3 |

#### Preconditions
- Device has current firmware version A
- Previous firmware version B is available (backup)
- Upgrade can be artificially failed (模拟失败场景)
- Rollback is enabled in configuration

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 记录当前固件版本 A | API返回firmware_version = A |
| 2 | 开始升级到新固件版本 C | 任务创建，progress开始更新 |
| 3 | 在升级进度达到50%时模拟失败 (如断开网络/模拟设备重启失败) | 升级任务失败，status="failed" |
| 4 | 观察系统自动触发rollback | 新任务创建: type="rollback" |
| 5 | 监控rollback进度 | progress从0%更新到100% |
| 6 | rollback完成后验证设备版本 | firmware_version恢复为A (或B，取决于备份策略) |
| 7 | 检查设备可用性 | 设备状态为"Online"，可以正常响应命令 |
| 8 | 检查任务历史 | 包含upgrade任务(failed)和rollback任务(completed) |
| 9 | 检查审计日志 | 记录升级失败和自动回滚事件 |

#### Postconditions
- Device is rolled back to previous firmware
- Device remains operational
- Failure and rollback are logged

---

### FUNC-004: Batch Firmware Upgrade

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-008-004 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Batch Firmware Upgrade to Multiple Devices |
| **Related Requirement** | DM-FR-004, TS-FR-002 |
| **Related Verification Step** | verification_step_2 |

#### Preconditions
- 至少3台设备在线且型号相同
- 固件文件已验证并可用
- Batch upgrade task can be created

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 创建批量升级任务: `POST /api/v1/tasks` with type="firmware_upgrade", target_devices=[dev1, dev2, dev3] | 返回201，task_id |
| 2 | 查询任务详情 | 包含3个子任务，每个对应一台设备 |
| 3 | 监控整体进度 | 总进度 = (子任务1进度 + 子任务2进度 + 子任务3进度) / 3 |
| 4 | 监控各子任务进度 | 每个子任务独立报告0%-100% |
| 5 | 等待所有设备升级完成 | 所有子任务status="completed" |
| 6 | 验证每台设备固件版本 | 全部更新为新版本 |
| 7 | 验证升级时间 | 总时间 < 单台升级时间 × 3 (证明并行执行) |
| 8 | 检查并发限制 | 同时升级的设备数 <= 配置的并发限制 |

#### Postconditions
- All devices upgraded to new firmware
- Batch progress is accurately reported
- Upgrade time demonstrates parallelism

---

### BNDRY-001: Invalid Firmware URL and Malformed Checksum

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-008-001 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Invalid Firmware URL and Malformed Checksum Handling |
| **Related Requirement** | DM-FR-004, SEC-NFR-003 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- hevi server is running
- Device registration is available (for URL validation)

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 提交无效URL: `POST /api/v1/firmwares` with URL="ftp://invalid-url/firmware.bin" | API返回400，错误"Invalid URL scheme" |
| 2 | 提交不可达URL: URL="https://non-existent-server-12345.com/firmware.bin" | 返回202但下载任务失败，状态变为"download_failed" |
| 3 | 提交无效checksum格式: checksum="invalid_hash" | API返回400，错误"Invalid SHA256 format" |
| 4 | 提交错误但格式正确的checksum: checksum="0000000000000000000000000000000000000000000000000000000000000000" | 下载成功但验证失败，状态"corrupted" |
| 5 | 提交超大固件URL (文件大小超过限制，如1GB) | 返回400或下载时失败并清理 |
| 6 | 检查存储空间 | 无效下载不会占用存储空间或被自动清理 |

#### Postconditions
- Invalid URLs are rejected or handled gracefully
- Malformed checksums are rejected
- System resources are protected

---

### BNDRY-002: Device Storage Exhaustion During Upgrade

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-008-002 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Device Storage Exhaustion Handling |
| **Related Requirement** | DM-FR-004, TS-FR-006 |
| **Related Verification Step** | verification_step_2 |

#### Preconditions
- Device with limited storage is available
- Firmware file size is known
- Storage pre-check is implemented

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 检查设备当前存储使用: `GET /api/v1/devices/{id}/storage` | 返回可用空间和已用空间 |
| 2 | 计算所需空间 (固件大小 + 保留空间) | - |
| 3 | 如果空间充足，先填充存储直到接近满 (可模拟) | - |
| 4 | 尝试启动升级 | API返回400或409，错误"Insufficient storage" |
| 5 | 检查任务状态 | 任务不会创建或立即失败 |
| 6 | 检查设备状态 | 设备保持当前状态，未被破坏 |
| 7 | 清理空间后重试 | 升级可以正常启动 |
| 8 | 在升级过程中模拟存储耗尽 (困难但重要) | 升级失败并触发rollback |

#### Postconditions
- Storage constraints are validated before upgrade
- Insufficient storage prevents upgrade start
- Device remains stable when space is low

---

### BNDRY-003: Firmware Upgrade Interruption and Resume

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-008-003 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Firmware Upgrade Interruption and Resume (断点续传) |
| **Related Requirement** | DM-FR-004 |
| **Related Verification Step** | verification_step_2 |

#### Preconditions
- Device supports firmware download resume
- Network can be controlled (断开/恢复)
- Firmware file is large enough (> 10MB) to allow interruption

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 开始固件下载任务 | 状态为"downloading"，progress从0%开始 |
| 2 | 在进度达到30%时断开网络 | 下载暂停，状态可能变为"download_paused" |
| 3 | 等待30秒 | - |
| 4 | 恢复网络连接 | 下载自动恢复，progress从约30%继续 |
| 5 | 验证断点续传 | 下载从断点继续，而非从头开始 |
| 6 | 重复步骤2-4多次 (如3次) | 每次都能正确恢复 |
| 7 | 等待下载完成 | 最终progress=100%，状态"available" |
| 8 | 验证文件完整性 | SHA256校验通过 |
| 9 | 检查下载时间 | 总时间 < 完全重新下载的时间 |

#### Postconditions
- Download can resume from interruption point
- File integrity is maintained
- Network interruptions don't corrupt download

---

## Traceability Matrix

| Case ID | Requirement | Verification Step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-008-001 | DM-FR-004, SEC-NFR-003 | verification_step_1 | PENDING |
| ST-FUNC-008-002 | DM-FR-004, WV-FR-002 | verification_step_2 | PENDING |
| ST-FUNC-008-003 | DM-FR-004, TS-FR-006, REL-NFR-004 | verification_step_3 | PENDING |
| ST-FUNC-008-004 | DM-FR-004, TS-FR-002 | verification_step_2 | PENDING |
| ST-BNDRY-008-001 | DM-FR-004, SEC-NFR-003 | verification_step_1 | PENDING |
| ST-BNDRY-008-002 | DM-FR-004, TS-FR-006 | verification_step_2 | PENDING |
| ST-BNDRY-008-003 | DM-FR-004 | verification_step_2 | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Test Type | Status | Execution Date | Executor | Notes |
|---------|-----------|--------|----------------|----------|-------|
| ST-FUNC-008-001 | Real | NOT_EXECUTED | - | - | 需要固件URL |
| ST-FUNC-008-002 | Real | NOT_EXECUTED | - | - | 需要支持升级的设备 |
| ST-FUNC-008-003 | Real | NOT_EXECUTED | - | - | 需要模拟失败机制 |
| ST-FUNC-008-004 | Real | NOT_EXECUTED | - | - | 需要多台设备 |
| ST-BNDRY-008-001 | Real | NOT_EXECUTED | - | - | - |
| ST-BNDRY-008-002 | Real | NOT_EXECUTED | - | - | 需要存储控制 |
| ST-BNDRY-008-003 | Real | NOT_EXECUTED | - | - | 需要断点续传支持 |

---

## Document Control

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | 2025-03-20 | System | Initial creation per ISO/IEC/IEEE 29119-3 |

---

*End of Document*
