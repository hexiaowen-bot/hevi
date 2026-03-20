# Feature 7: Remote Command Execution - System Test Cases

## Document Header

| Field | Value |
|-------|-------|
| **Feature ID** | 7 |
| **Feature Title** | Remote Command Execution |
| **Category** | device |
| **Description** | Execute shell commands on devices and return output with timeout handling |
| **Priority** | high |
| **Related Requirements** | DM-FR-006 (远程命令执行), TS-FR-002 (并行任务执行), PERF-NFR-002 (响应时间), TS-FR-005 (任务超时与重试) |
| **Verification Steps** | 1. 'uptime' command returns output within 10 seconds<br>2. Timeout expires cancels execution and returns partial output<br>3. Parallel execution on multiple devices collects all results |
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

### FUNC-001: Single Command Execution Success

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-007-001 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Single Command Execution Success - Uptime |
| **Related Requirement** | DM-FR-006, PERF-NFR-002 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- hevi server is running
- Device is online and connected
- SSH connection is established
- Command execution permissions are granted

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 调用 `POST /api/v1/devices/{device_id}/execute` with body: `{"command": "uptime"}` | API立即返回202 Accepted，包含execution_id |
| 2 | 记录请求发送时间T1 | - |
| 3 | 轮询查询执行结果 `GET /api/v1/executions/{execution_id}` (间隔500ms) | 状态从"pending" → "running" → "completed" |
| 4 | 记录响应接收时间T2 | T2 - T1 < 10秒 |
| 5 | 验证返回结果 | 包含stdout字段，内容匹配uptime输出格式 (如:"load average:") |
| 6 | 验证exit_code | 值为0，表示成功 |
| 7 | 检查stderr | 为空字符串或null |

#### Postconditions
- Command execution is logged
- Execution result is stored
- Device remains connected

---

### FUNC-002: Command Timeout and Cancellation

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-007-002 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Command Timeout and Partial Output Retrieval |
| **Related Requirement** | DM-FR-006, TS-FR-005 |
| **Related Verification Step** | verification_step_2 |

#### Preconditions
- Device is online and connected
- Timeout is configured (default 10 seconds)
- Long-running command is prepared: `sleep 30 && echo done`

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 发送长时命令: `POST /api/v1/devices/{device_id}/execute` with `{"command": "for i in {1..30}; do echo line_$i; sleep 1; done", "timeout": 5}` | 返回202，execution_id |
| 2 | 等待5秒 (timeout时间) | - |
| 3 | 查询执行状态 `GET /api/v1/executions/{execution_id}` | 状态为"timeout" |
| 4 | 检查结果内容 | stdout包含已生成的行 (如 line_1 到 line_5) |
| 5 | 检查exit_code | 值为null或-1 (表示被终止) |
| 6 | 检查stderr | 可能包含"terminated"或"killed"信息 |
| 7 | 登录设备验证进程 | `sleep`进程已被终止，不再运行 |
| 8 | 检查metrics: `command_timeouts_total` | 计数器+1 |

#### Postconditions
- Long-running command is terminated
- Partial output is preserved and returned
- Device process is cleaned up

---

### FUNC-003: Parallel Command Execution on Multiple Devices

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-007-003 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Parallel Command Execution on Multiple Devices |
| **Related Requirement** | DM-FR-006, TS-FR-002, PERF-NFR-001 |
| **Related Verification Step** | verification_step_3 |

#### Preconditions
- 至少3台设备在线且已连接
- 所有设备支持SSH命令执行
- Task scheduler is running

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 创建批量命令执行任务 `POST /api/v1/tasks` with: `{"type": "command", "target_devices": ["dev1", "dev2", "dev3"], "command": "hostname"}` | 返回201，task_id |
| 2 | 记录任务开始时间T1 | - |
| 3 | 监控任务进度 `GET /api/v1/tasks/{task_id}/progress` | 显示3个子任务，进度同步更新 |
| 4 | 等待任务完成 (最长30秒) | - |
| 5 | 查询任务结果 `GET /api/v1/tasks/{task_id}` | 状态为"completed" |
| 6 | 验证3个子任务结果 | 每个子任务都有exit_code=0，stdout包含各自hostname |
| 7 | 检查执行时间 | 总时间 < 单个设备执行时间的2倍 (证明并行执行) |
| 8 | 验证子任务开始时间 | 3个子任务start_at时间差 < 2秒 |

#### Postconditions
- All subtasks completed successfully
- Results are aggregated in task
- Execution time demonstrates parallelism

---

### FUNC-004: Command Execution Failure Handling

| Field | Value |
|-------|-------|
| **Case ID** | ST-FUNC-007-004 |
| **Category** | FUNC |
| **Test Type** | Real |
| **Title** | Command Execution Failure and Error Reporting |
| **Related Requirement** | DM-FR-006, TS-FR-005 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- Device is online and connected
- Invalid command and valid command are prepared

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 执行不存在的命令: `POST /execute` with `{"command": "invalid_command_xyz"}` | 返回202 |
| 2 | 查询执行结果 | 状态为"completed" (执行完成，尽管命令失败) |
| 3 | 检查exit_code | 值为非零 (如 127 for command not found) |
| 4 | 检查stderr | 包含错误信息 (如 "command not found") |
| 5 | 执行权限不足命令: `{"command": "cat /root/.ssh/id_rsa"}` | 返回202 |
| 6 | 查询结果 | exit_code != 0, stderr包含"Permission denied" |
| 7 | 检查审计日志 | 记录所有命令执行，包括失败的 |

#### Postconditions
- Failed commands are properly reported
- Error details are captured
- Audit trail is complete

---

### BNDRY-001: Empty Command Handling

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-007-001 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Empty Command String Handling |
| **Related Requirement** | DM-FR-006, SEC-NFR-003 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- Device is online and connected
- API authentication is valid

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 发送空命令: `POST /execute` with `{"command": ""}` | API返回400 Bad Request |
| 2 | 检查错误响应 | 包含字段错误: "command cannot be empty" |
| 3 | 发送空白字符命令: `{"command": "   "}` | API返回400 |
| 4 | 发送null命令: `{"command": null}` | API返回400或422 |
| 5 | 省略command字段: `{}` | API返回400，提示缺少必需字段 |
| 6 | 检查metrics: `invalid_requests_total` | 计数器增加 |
| 7 | 验证设备未受影响 | 设备上未创建异常进程 |

#### Postconditions
- Empty commands are rejected
- Input validation is enforced
- System remains stable

---

### BNDRY-002: Maximum Concurrent Command Limit

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-007-002 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Maximum Concurrent Command Execution Limit |
| **Related Requirement** | PERF-NFR-001, TS-FR-002 |
| **Related Verification Step** | verification_step_3 |

#### Preconditions
- System configured with max concurrent command limit (e.g., 10)
- 15台设备在线且可用

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 同时向15台设备发送长时命令 (sleep 10) | 返回15个execution_id |
| 2 | 立即查询所有执行状态 | 最多10个处于"running"，其余为"pending" |
| 3 | 监控metrics: `command_execution_active` | 值不超过10 |
| 4 | 等待10秒 | - |
| 5 | 再次检查状态 | 前10个完成，pending的开始执行 |
| 6 | 检查队列等待时间 | pending任务等待时间 < 15秒 |
| 7 | 验证所有15个命令最终完成 | 全部状态为"completed"或"timeout" |
| 8 | 检查系统资源 | CPU/内存使用在合理范围内 |

#### Postconditions
- Concurrent limit is respected
- Excess commands are queued
- All commands eventually execute

---

### BNDRY-003: Command with Maximum Output Size

| Field | Value |
|-------|-------|
| **Case ID** | ST-BNDRY-007-003 |
| **Category** | BNDRY |
| **Test Type** | Real |
| **Title** | Command with Maximum Output Size Handling |
| **Related Requirement** | DM-FR-006, PERF-NFR-003 |
| **Related Verification Step** | verification_step_1 |

#### Preconditions
- Device is online and connected
- Output size limit is configured (e.g., 1MB)

#### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 执行生成大量输出的命令: `{"command": "cat /dev/urandom | head -c 2M | base64"}` | 返回202 |
| 2 | 查询执行结果 | 命令完成，exit_code=0 |
| 3 | 检查stdout大小 | 不超过配置的最大值 (如1MB) |
| 4 | 检查返回内容 | 包含截断提示或完整截断处理 |
| 5 | 执行正常小输出命令作为对比 | 完整返回，无截断 |
| 6 | 检查内存使用 | 无内存泄漏，内存使用稳定 |
| 7 | 检查响应时间 | 大输出命令响应时间 < 30秒 |

#### Postconditions
- Large outputs are handled gracefully
- Output size limits are enforced
- System resources are protected

---

## Traceability Matrix

| Case ID | Requirement | Verification Step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-007-001 | DM-FR-006, PERF-NFR-002 | verification_step_1 | PENDING |
| ST-FUNC-007-002 | DM-FR-006, TS-FR-005 | verification_step_2 | PENDING |
| ST-FUNC-007-003 | DM-FR-006, TS-FR-002, PERF-NFR-001 | verification_step_3 | PENDING |
| ST-FUNC-007-004 | DM-FR-006, TS-FR-005 | verification_step_1 | PENDING |
| ST-BNDRY-007-001 | DM-FR-006, SEC-NFR-003 | verification_step_1 | PENDING |
| ST-BNDRY-007-002 | PERF-NFR-001, TS-FR-002 | verification_step_3 | PENDING |
| ST-BNDRY-007-003 | DM-FR-006, PERF-NFR-003 | verification_step_1 | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Test Type | Status | Execution Date | Executor | Notes |
|---------|-----------|--------|----------------|----------|-------|
| ST-FUNC-007-001 | Real | NOT_EXECUTED | - | - | 需要SSH连接设备 |
| ST-FUNC-007-002 | Real | NOT_EXECUTED | - | - | 需要timeout配置 |
| ST-FUNC-007-003 | Real | NOT_EXECUTED | - | - | 需要多台设备 |
| ST-FUNC-007-004 | Real | NOT_EXECUTED | - | - | - |
| ST-BNDRY-007-001 | Real | NOT_EXECUTED | - | - | - |
| ST-BNDRY-007-002 | Real | NOT_EXECUTED | - | - | 需要配置并发限制 |
| ST-BNDRY-007-003 | Real | NOT_EXECUTED | - | - | 需要配置输出限制 |

---

## Document Control

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | 2025-03-20 | System | Initial creation per ISO/IEC/IEEE 29119-3 |

---

*End of Document*
