# Feature 5: Device Connection Management - System Test Cases

## Document Header

| Field | Value |
|-------|-------|
| **Feature ID** | 5 |
| **Feature Title** | Device Connection Management |
| **Category** | device |
| **Description** | Implement SSH and HTTP connection handling with authentication and pooling |
| **Priority** | high |
| **Related Requirements** | DM-FR-002 (设备连接与认证), PERF-NFR-002 (响应时间), REL-NFR-003 (故障恢复), SEC-NFR-001 (通信加密) |
| **Verification Steps** | 1. Connection establishment >99% success rate<br>2. Connection pool reuse up to limit<br>3. Idle connection timeout cleanup |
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

### FUNC-001: Successful SSH Connection Establishment

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-005-001 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Successful SSH Connection Establishment |
| **Related Requirement** | DM-FR-002 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- hevi server is running and accessible
- Target device with OpenFang firmware is online and reachable via network
- Valid SSH credentials (username and private key) are available
- Device IP address is known

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 调用 REST API `POST /api/v1/devices/{device_id}/connect` 使用SSH认证方式，传入有效的SSH私钥和用户名 | API返回200状态码，响应包含connection_id和connected_at时间戳 |
| 2 | 查询设备状态 `GET /api/v1/devices/{device_id}` | 设备状态显示为"Online"，connection字段不为空 |
| 3 | 验证连接池状态 (通过metrics端点 `/metrics`) | 连接池指标显示活跃连接数+1 |
| 4 | 保持连接5分钟后检查连接状态 | 连接仍然活跃，last_seen字段已更新 |

#### Postconditions
- SSH connection is established and stored in connection pool
- Device status is "Online" in database
- Connection metrics are updated

---

### FUNC-002: HTTP Token Authentication Connection

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-005-002 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | HTTP Token Authentication Connection |
| **Related Requirement** | DM-FR-002, SEC-NFR-001 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- hevi server is running
- Target device supports HTTP API with Token认证
- Valid authentication token is configured on device

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 调用 `POST /api/v1/devices/{device_id}/connect` 使用HTTP Token方式，传入有效token | API返回200，响应包含connection_id |
| 2 | 通过gRPC接口调用 `Connect` 方法验证连接 | gRPC返回成功的Connection对象 |
| 3 | 检查网络抓包或TLS日志 | 所有通信使用TLS 1.3加密 |
| 4 | 发送测试HTTP请求到设备API | 设备正常响应，返回预期数据 |

#### Postconditions
- HTTP connection is established with TLS encryption
- Token is validated and cached for subsequent requests

---

### FUNC-003: Connection Pool Reuse

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-005-003 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Connection Pool Reuse Verification |
| **Related Requirement** | DM-FR-002 |
| **Related Verification Step** | verification_step_2 |

#### Preconditions
- 10台在线设备已通过SSH连接
- 连接池配置的最大连接数 >= 10
- 连接池metrics监控已启用

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 记录当前连接池统计: `GET /metrics` 提取connection_pool_active和connection_pool_total | 初始活跃连接数为0 |
| 2 | 对同一台设备发起5次连续的连接请求 (间隔1秒) | 只有第1次创建新连接，后4次复用已有连接 |
| 3 | 检查metrics: `connection_pool_reused` 计数器 | 显示4次复用 |
| 4 | 向10台不同设备同时发起连接请求 | 创建10个新连接，无等待 |
| 5 | 向第11台设备发起连接 (超过当前池大小) | 正常建立连接或根据配置等待/拒绝 |

#### Postconditions
- Connection reuse metrics are updated correctly
- Pool capacity limits are respected

---

### FUNC-004: Connection Authentication Failure Handling

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-005-004 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Connection Authentication Failure Handling |
| **Related Requirement** | DM-FR-002, SEC-NFR-002 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- hevi server is running
- Target device is online
- Invalid credentials are prepared

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 使用错误的SSH密码调用连接API | API返回401 Unauthorized，错误信息包含"authentication failed" |
| 2 | 使用无效的Token调用HTTP连接 | API返回401，metrics中`auth_failures_total`计数+1 |
| 3 | 连续5次使用错误凭证尝试连接 | 第5次返回429 Too Many Requests (速率限制触发) |
| 4 | 检查审计日志 `GET /api/v1/audit-logs` | 包含5条认证失败记录，含时间戳、IP、设备ID |
| 5 | 等待1分钟后使用正确凭证连接 | 连接成功，返回200 |

#### Postconditions
- Failed authentication attempts are logged
- Rate limiting is triggered after threshold
- Audit trail is complete

---

### BNDRY-001: Idle Connection Timeout and Cleanup

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-005-001 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Idle Connection Timeout and Automatic Cleanup |
| **Related Requirement** | DM-FR-002, REL-NFR-003 |
| **Related Verification Step** | verification_step_3 |

#### Preconditions
- Connection pool idle_timeout设置为30秒 (测试配置)
- 一台设备已建立SSH连接
- 连接处于空闲状态 (无操作)

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 建立连接并记录connection_id，立即查询状态确认连接存在 | API返回200，connection_id有效 |
| 2 | 等待15秒 (未超过timeout)，查询连接状态 | 连接仍然有效，状态为"idle" |
| 3 | 等待45秒 (超过30秒timeout)，查询连接状态 | 连接已断开，状态显示"disconnected" |
| 4 | 检查metrics: `connection_pool_idle_removed_total` | 计数器+1 |
| 5 | 尝试复用已超时的connection_id执行命令 | API返回404或409，提示连接已过期 |
| 6 | 检查数据库中设备状态 | last_seen为超时前的时间，status可能变为"Offline" |

#### Postconditions
- Idle connections are cleaned up after timeout
- Metrics reflect cleanup operations
- Device status is updated appropriately

---

### BNDRY-002: Connection Pool Maximum Limit

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-005-002 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Connection Pool Maximum Limit Enforcement |
| **Related Requirement** | PERF-NFR-001 |
| **Related Verification Step** | verification_step_2 |

#### Preconditions
- 连接池max_connections设置为5 (测试配置)
- 至少6台在线设备可用

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 连接前5台设备，全部成功 | 5个连接都处于active状态 |
| 2 | 检查metrics: `connection_pool_active` | 显示值为5，`connection_pool_max`显示为5 |
| 3 | 尝试连接第6台设备 | 根据策略: a) 等待直到有连接释放，或b) 返回503 Service Unavailable |
| 4 | 断开第1台设备的连接 `POST /devices/{id}/disconnect` | 第1台设备断开成功，连接池active变为4 |
| 5 | 再次尝试连接第6台设备 | 连接成功，连接池active回到5 |
| 6 | 验证连接总数未超过限制 | metrics显示active <= max |

#### Postconditions
- Pool limit is never exceeded
- Proper error handling or waiting mechanism is in place

---

### BNDRY-003: Network Partition Recovery

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-005-003 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Network Partition and Connection Recovery |
| **Related Requirement** | REL-NFR-003, ASM-002 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- 设备已通过SSH连接且状态为Online
- 网络模拟工具可用 (如iptables或tc)
- 重试策略配置为最多3次，指数退避

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 模拟网络分区: 临时阻断到设备的网络 (iptables -A OUTPUT -d {device_ip} -j DROP) | 网络不可达 |
| 2 | 等待30秒，检查设备状态 | 状态变为"Offline"或"Unreachable" |
| 3 | 检查系统日志或metrics | 显示连接断开和重试尝试 |
| 4 | 恢复网络连接 (iptables -D OUTPUT -d {device_ip} -j DROP) | 网络恢复 |
| 5 | 等待自动重连 (最多30秒) | 系统自动尝试重连，成功后状态变为"Online" |
| 6 | 验证连接可用性: 执行简单命令 | 命令执行成功，响应时间正常 |

#### Postconditions
- Connection is automatically re-established after network recovery
- Retry attempts are logged
- System maintains >99% eventual success rate

---

## Traceability Matrix

| Case ID | Requirement | Verification Step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-005-001 | DM-FR-002 | verification_step_1 | PENDING |
| ST-FUNC-005-002 | DM-FR-002, SEC-NFR-001 | verification_step_1 | PENDING |
| ST-FUNC-005-003 | DM-FR-002 | verification_step_2 | PENDING |
| ST-FUNC-005-004 | DM-FR-002, SEC-NFR-002 | verification_step_1 | PENDING |
| ST-BNDRY-005-001 | DM-FR-002, REL-NFR-003 | verification_step_3 | PENDING |
| ST-BNDRY-005-002 | PERF-NFR-001 | verification_step_2 | PENDING |
| ST-BNDRY-005-003 | REL-NFR-003, ASM-002 | verification_step_1 | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Test Type | Status | Execution Date | Executor | Notes |
|---------|-----------|--------|----------------|----------|-------|
| ST-FUNC-005-001 | Real | NOT_EXECUTED | - | - | 需要在线设备 |
| ST-FUNC-005-002 | Real | NOT_EXECUTED | - | - | 需要HTTP API支持 |
| ST-FUNC-005-003 | Real | NOT_EXECUTED | - | - | 需要多台设备 |
| ST-FUNC-005-004 | Real | NOT_EXECUTED | - | - | - |
| ST-BNDRY-005-001 | Real | NOT_EXECUTED | - | - | 需要配置idle timeout |
| ST-BNDRY-005-002 | Real | NOT_EXECUTED | - | - | 需要配置max pool size |
| ST-BNDRY-005-003 | Real | NOT_EXECUTED | - | - | 需要网络模拟工具 |

---

## Document Control

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | 2025-03-20 | System | Initial creation per ISO/IEC/IEEE 29119-3 |

---

*End of Document*
