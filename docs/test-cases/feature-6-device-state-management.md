# Feature 6: Device State Management - System Test Cases

## Document Header

| Field | Value |
|-------|-------|
| **Feature ID** | 6 |
| **Feature Title** | Device State Management |
| **Category** | device |
| **Description** | Track device online/offline status with health checks and state transitions |
| **Priority** | high |
| **Related Requirements** | DM-FR-003 (设备状态监控), PERF-NFR-002 (响应时间), REL-NFR-001 (系统可用性), MAINT-NFR-003 (健康检查) |
| **Verification Steps** | 1. Health check success keeps status Online with updated last_seen<br>2. 3 consecutive failures transition to Offline<br>3. Recovery check transitions back to Online |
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

### FUNC-001: Successful Health Check Maintains Online Status

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-006-001 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Successful Health Check Maintains Online Status |
| **Related Requirement** | DM-FR-003, MAINT-NFR-003 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- hevi server is running
- Device is connected and status is "Online"
- Health check interval is configured (default 5 seconds)
- Device is reachable and responsive

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 查询设备初始状态 `GET /api/v1/devices/{device_id}` | 状态为"Online"，记录last_seen时间戳T1 |
| 2 | 等待一个健康检查周期 (5秒) | - |
| 3 | 再次查询设备状态 | 状态仍为"Online"，last_seen已更新为T2 (> T1) |
| 4 | 通过WebSocket订阅设备状态更新 | 收到状态推送消息，status为"online" |
| 5 | 检查metrics: `health_check_success_total` | 计数器增加，device_id标签正确 |
| 6 | 验证health check响应时间 | 延迟 < 200ms (满足PERF-NFR-002) |

#### Postconditions
- Device remains in Online status
- last_seen is updated after each successful health check
- Health check metrics are recorded

---

### FUNC-002: State Transition to Offline After Consecutive Failures

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-006-002 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | State Transition to Offline After Consecutive Failures |
| **Related Requirement** | DM-FR-003, REL-NFR-001 |
| **Related Verification Step** | verification_step_2 |

#### Preconditions
- Device is connected and status is "Online"
- Health check interval is 5 seconds
- Consecutive failure threshold is configured as 3
- Network control available to simulate failures

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 确认设备当前状态为"Online" | API返回status: "Online" |
| 2 | 阻断设备网络连接 (iptables DROP) | 网络不可达 |
| 3 | 等待第1次健康检查失败 (约5秒) | 检查metrics: `health_check_failures_total{device_id} = 1`，状态仍为"Online" |
| 4 | 等待第2次健康检查失败 (约10秒) | metrics显示failures = 2，状态仍为"Online" |
| 5 | 等待第3次健康检查失败 (约15秒) | metrics显示failures = 3 |
| 6 | 查询设备状态 `GET /api/v1/devices/{device_id}` | 状态变为"Offline" |
| 7 | 检查WebSocket推送 | 收到状态变更通知: "online" → "offline" |
| 8 | 检查审计日志 | 包含设备离线事件记录 |

#### Postconditions
- Device status is "Offline"
- 3 consecutive failures are recorded in metrics
- State change event is logged and published

---

### FUNC-003: Recovery Transition Back to Online

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-006-003 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Recovery Transition Back to Online |
| **Related Requirement** | DM-FR-003, REL-NFR-003 |
| **Related Verification Step** | verification_step_3 |

#### Preconditions
- Device status is "Offline" (from previous failure scenario)
- Network connectivity can be restored
- Health check mechanism is active

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 验证设备当前状态为"Offline" | API返回status: "Offline" |
| 2 | 恢复网络连接 (移除iptables规则) | 网络恢复 |
| 3 | 等待下一次健康检查周期 | - |
| 4 | 查询设备状态 | 状态自动变为"Online" |
| 5 | 检查last_seen字段 | 已更新为最新健康检查时间 |
| 6 | 验证WebSocket通知 | 收到"offline" → "online"状态变更 |
| 7 | 检查metrics: `device_state_changes_total{from="offline",to="online"}` | 计数器+1 |

#### Postconditions
- Device status is restored to "Online"
- Recovery event is logged
- Health check resumes normal operation

---

### FUNC-004: Health Check Status Broadcast via WebSocket

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-006-004 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Health Check Status Broadcast via WebSocket |
| **Related Requirement** | DM-FR-003, AI-FR-003 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- WebSocket服务正常运行
- 客户端已建立WebSocket连接
- 至少一台设备已连接

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 建立WebSocket连接到 `wss://{server}/ws/devices` | 连接成功，收到欢迎消息 |
| 2 | 订阅设备状态更新 (发送订阅消息) | 收到确认消息 |
| 3 | 触发设备健康检查 (等待或手动触发) | 收到状态推送消息，格式:`{"device_id":"...","status":"online","last_seen":"..."}` |
| 4 | 模拟设备离线 (3次失败) | 收到离线推送: `{"device_id":"...","status":"offline","reason":"health_check_failed"}` |
| 5 | 恢复设备在线 | 收到在线推送: `{"device_id":"...","status":"online"}` |
| 6 | 验证消息延迟 | 从状态变更到WebSocket推送 < 2秒 |

#### Postconditions
- WebSocket broadcasts are working correctly
- Status updates are delivered in real-time
- Message format is consistent

---

### BNDRY-001: Rapid State Flapping Prevention

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-006-001 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Rapid State Flapping Prevention |
| **Related Requirement** | DM-FR-003, REL-NFR-001 |
| **Related Verification Step** | verification_step_2 |

#### Preconditions
- Device is in "Online" state
- Health check interval is 5 seconds
- 状态防抖机制已启用 (例如: 状态变更冷却期10秒)

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 阻断网络3秒，然后恢复 | 第1次健康检查失败，但状态保持"Online" (失败次数=1) |
| 2 | 网络恢复后等待 | 健康检查成功，失败计数器重置 |
| 3 | 再次阻断3秒，恢复，重复3次 | 每次短暂中断不会导致状态变更 (未达到3次连续失败) |
| 4 | 检查metrics: `device_state_changes_total` | 状态变更次数 <= 1 (没有频繁切换) |
| 5 | 检查设备最终状态 | 保持"Online" |
| 6 | 检查日志 | 记录失败的health check但未触发状态变更 |

#### Postconditions
- State transitions are stable
- Brief network interruptions don't cause status flapping
- System resilience is maintained

---

### BNDRY-002: Zero Device Health Check

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-006-002 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Empty Device List Health Check Handling |
| **Related Requirement** | DM-FR-003 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- hevi server is running
- 系统中没有注册任何设备

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 查询所有设备状态 `GET /api/v1/devices` | 返回空列表 `[]`，HTTP 200 |
| 2 | 检查health check scheduler状态 | 没有活跃的health check任务 |
| 3 | 检查metrics: `health_check_scheduled_total` | 值为0 |
| 4 | 检查CPU/内存使用率 | 资源占用正常，无空转循环 |
| 5 | 检查日志 | 无错误日志，或仅记录"No devices to check"信息级别日志 |
| 6 | 注册第一台设备后立即检查 | health check自动启动 |

#### Postconditions
- System handles empty device list gracefully
- No resource waste on empty health check loops
- Ready to accept new devices

---

### BNDRY-003: Maximum Concurrent Health Checks

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-006-003 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Maximum Concurrent Health Check Load |
| **Related Requirement** | PERF-NFR-001, SCAL-NFR-002 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- hevi server configured for max load testing
- 100台设备已注册并连接 (模拟或真实设备)
- Health check interval: 5 seconds

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 启动100台设备的健康检查 | 所有设备开始周期性健康检查 |
| 2 | 监控metrics: `health_check_concurrent` | 并发数 <= 配置的并发上限 (如10) |
| 3 | 等待3个完整周期 (15秒)，记录所有设备的响应 | 每台设备至少完成3次健康检查 |
| 4 | 检查健康检查延迟分布 | P95延迟 < 1秒 |
| 5 | 检查系统资源使用 | CPU < 50%, 内存增长可控 |
| 6 | 随机使10台设备离线 | 90台保持Online，10台状态正确变为Offline |
| 7 | 检查health check失败处理 | 失败检查不影响其他设备的正常检查 |

#### Postconditions
- System handles maximum configured device load
- Health check performance remains within bounds
- Failed checks don't impact overall system stability

---

## Traceability Matrix

| Case ID | Requirement | Verification Step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-006-001 | DM-FR-003, MAINT-NFR-003 | verification_step_1 | PENDING |
| ST-FUNC-006-002 | DM-FR-003, REL-NFR-001 | verification_step_2 | PENDING |
| ST-FUNC-006-003 | DM-FR-003, REL-NFR-003 | verification_step_3 | PENDING |
| ST-FUNC-006-004 | DM-FR-003, AI-FR-003 | verification_step_1 | PENDING |
| ST-BNDRY-006-001 | DM-FR-003, REL-NFR-001 | verification_step_2 | PENDING |
| ST-BNDRY-006-002 | DM-FR-003 | verification_step_1 | PENDING |
| ST-BNDRY-006-003 | PERF-NFR-001, SCAL-NFR-002 | verification_step_1 | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Test Type | Status | Execution Date | Executor | Notes |
|---------|-----------|--------|----------------|----------|-------|
| ST-FUNC-006-001 | Real | NOT_EXECUTED | - | - | 需要已连接设备 |
| ST-FUNC-006-002 | Real | NOT_EXECUTED | - | - | 需要网络控制 |
| ST-FUNC-006-003 | Real | NOT_EXECUTED | - | - | 依赖FUNC-002 |
| ST-FUNC-006-004 | Real | NOT_EXECUTED | - | - | 需要WebSocket |
| ST-BNDRY-006-001 | Real | NOT_EXECUTED | - | - | - |
| ST-BNDRY-006-002 | Real | NOT_EXECUTED | - | - | - |
| ST-BNDRY-006-003 | Real | NOT_EXECUTED | - | - | 需要100台设备或模拟器 |

---

## Document Control

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | 2025-03-20 | System | Initial creation per ISO/IEC/IEEE 29119-3 |

---

*End of Document*
