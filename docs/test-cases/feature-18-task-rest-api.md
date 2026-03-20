# Feature #18: Task REST API - System Test Cases

**Feature ID**: 18  
**Feature Title**: Task REST API  
**Category**: api  
**Priority**: high  
**Date**: 2025-03-20  
**Standard**: ISO/IEC/IEEE 29119-3  
**Related Requirements**: TS-FR-001, TS-FR-003, TS-FR-005, AI-FR-001, AI-FR-003, PERF-NFR-002, SEC-NFR-003  

---

## Test Case Summary

| Category | Count | Description |
|----------|-------|-------------|
| FUNC (Functional) | 3 | Happy path and error path testing |
| BNDRY (Boundary) | 2 | Edge cases, timeout, payload limits |
| SEC (Security) | 2 | Auth, input validation, DoS prevention |
| **Total** | **7** | |

---

## Test Cases

### ST-FUNC-018-001: Create Task Returns 201 with Task ID

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证POST /api/v1/tasks能够创建任务并返回201状态码和任务ID。

**Preconditions**:
1. hevi服务器已启动并运行
2. 任务调度服务可用
3. 数据库中有可用的目标设备（至少1台）
4. 用户已认证并持有有效的JWT令牌

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 获取可用设备ID: `DEVICE_ID=$(curl -s -H "Authorization: Bearer $TOKEN" http://localhost:8080/api/v1/devices | jq -r '.data[0].id')` | 设备ID获取成功 |
| 2 | 构造有效任务定义: `{"name": "Firmware Upgrade", "description": "Upgrade firmware on test devices", "target_devices": ["$DEVICE_ID"], "operations": [{"type": "firmware_upgrade", "version": "2.0.1"}], "timeout": 600, "retry_policy": {"max_retries": 3}}` | 请求体构造完成 |
| 3 | 发送POST请求创建任务: `curl -X POST http://localhost:8080/api/v1/tasks -H "Content-Type: application/json" -H "Authorization: Bearer $TOKEN" -d '{"name":"Firmware Upgrade","description":"Test task","target_devices":["'$DEVICE_ID'"],"operations":[{"type":"firmware_upgrade","version":"2.0.1"}],"timeout":600}'` | 请求发送成功 |
| 4 | 检查HTTP响应状态码 | 状态码为201 Created |
| 5 | 检查响应Location头 | 包含新建任务的URL，如 `/api/v1/tasks/{task_id}` |
| 6 | 验证响应体包含任务ID | 包含 `id` 字段，格式为UUID |
| 7 | 验证响应体包含任务状态 | `status` 字段值为 `pending` 或 `created` |
| 8 | 验证响应体包含创建时间 | 包含 `created_at` 时间戳 |
| 9 | 验证响应体包含完整任务定义 | 返回的task对象与请求一致 |
| 10 | 通过GET请求验证任务已创建: `curl -X GET "http://localhost:8080/api/v1/tasks/$TASK_ID" -H "Authorization: Bearer $TOKEN"` | 任务可查询，状态一致 |

**Postconditions**:
- 任务已持久化到数据库
- 任务进入调度队列
- 任务ID可用于后续操作

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: TS-FR-001, AI-FR-001  

---

### ST-FUNC-018-002: Task Progress SSE Stream

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证GET /api/v1/tasks/{id}/progress配合Accept: text/event-stream头返回SSE事件流。

**Preconditions**:
1. hevi服务器已启动并运行
2. 存在一个正在运行的任务（status为running）
3. WebSocket/SSE服务可用
4. 用户已认证

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 创建一个长时间运行的任务（如批量设备诊断） | 任务创建成功，状态为pending |
| 2 | 启动任务或等待任务自动启动 | 任务状态变为running |
| 3 | 记录任务ID: `TASK_ID=<created_task_id>` | 任务ID记录完成 |
| 4 | 发送SSE请求获取进度流: `curl -N -H "Accept: text/event-stream" -H "Authorization: Bearer $TOKEN" "http://localhost:8080/api/v1/tasks/$TASK_ID/progress"` | 连接建立，流式响应开始 |
| 5 | 检查响应Content-Type头 | Content-Type为 `text/event-stream` |
| 6 | 检查响应Transfer-Encoding头 | 值为 `chunked` |
| 7 | 验证SSE格式 | 数据行以 `data:` 开头 |
| 8 | 解析第一个SSE事件 | JSON包含 `progress_percent`, `status`, `completed_count`, `total_count` |
| 9 | 持续接收事件并验证进度更新 | progress_percent 从0递增，状态变化事件被推送 |
| 10 | 等待任务完成，验证最终事件 | 最终事件 status 为 `completed`，progress_percent 为 100 |
| 11 | 验证连接正常关闭 | 任务完成后连接优雅关闭 |

**Postconditions**:
- SSE连接已关闭
- 任务状态可正常查询
- 无连接泄漏

**Verification Step Mapping**: verification_step_2  
**SRS Trace**: TS-FR-003, AI-FR-003  

---

### ST-FUNC-018-003: Retry Failed Subtasks

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证POST /api/v1/tasks/{id}/retry能够重试失败子任务并返回更新后的任务状态。

**Preconditions**:
1. hevi服务器已启动并运行
2. 存在一个已完成但有失败子任务的任务
3. 失败原因是可重试的（如临时网络问题）
4. 用户已认证

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 查询任务列表，找到status为completed但有failed子任务的任务: `curl -X GET "http://localhost:8080/api/v1/tasks?status=completed" -H "Authorization: Bearer $TOKEN"` | 获取任务列表 |
| 2 | 选择一个有失败子任务的任务，记录ID: `TASK_ID=<task_id>` | 任务ID记录完成 |
| 3 | 获取任务详情，确认子任务状态: `curl -X GET "http://localhost:8080/api/v1/tasks/$TASK_ID" -H "Authorization: Bearer $TOKEN"` | 返回任务详情，包含subtasks数组 |
| 4 | 验证存在状态为failed的子任务 | 至少有一个subtask的status为failed |
| 5 | 记录失败子任务数量: `FAILED_COUNT=<count>` | 计数完成 |
| 6 | 发送重试请求: `curl -X POST "http://localhost:8080/api/v1/tasks/$TASK_ID/retry" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 7 | 检查HTTP响应状态码 | 状态码为200 OK 或 202 Accepted |
| 8 | 验证响应体包含更新后的任务 | 返回完整的task对象 |
| 9 | 检查任务状态变化 | status 变为 `retrying` 或保持 `running` |
| 10 | 轮询任务状态，等待重试完成 | 失败子任务被重新执行 |
| 11 | 验证重试后成功计数增加 | 成功子任务数量增加 |

**Postconditions**:
- 失败子任务已重新执行
- 任务状态正确更新
- 重试历史被记录

**Verification Step Mapping**: verification_step_3  
**SRS Trace**: TS-FR-005, AI-FR-001  

---

### ST-BNDRY-018-001: Task Payload Size Limits

**Category**: BNDRY  
**Test Type**: Real  
**Priority**: medium  

**Description**:  
验证任务创建API对请求体大小的限制处理。

**Preconditions**:
1. hevi服务器已启动并运行
2. 知道系统的请求体大小限制（如1MB）
3. 用户已认证

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 构造包含大量目标设备的大型任务（如1000个设备ID） | 大型请求体构造完成 |
| 2 | 发送请求: `curl -X POST http://localhost:8080/api/v1/tasks -H "Content-Type: application/json" -H "Authorization: Bearer $TOKEN" -d @large_task.json` | 请求发送成功 |
| 3 | 检查响应（如果超出限制） | 状态码为413 Payload Too Large |
| 4 | 构造正好在限制内的任务 | 中等大小请求体构造完成 |
| 5 | 发送请求 | 请求成功，返回201 |
| 6 | 构造超长任务名称（>255字符） | 超长字符串构造完成 |
| 7 | 发送请求: `curl -X POST http://localhost:8080/api/v1/tasks -H "Content-Type: application/json" -H "Authorization: Bearer $TOKEN" -d '{"name":"'$(python3 -c "print('A'*300)")'","target_devices":["id1"],"operations":[{"type":"test"}]}'` | 请求发送成功 |
| 8 | 检查响应 | 返回400错误，或名称被截断处理 |
| 9 | 构造包含深度嵌套JSON的请求（>10层） | 深度嵌套JSON构造完成 |
| 10 | 发送请求 | 返回400错误，或成功解析 |

**Postconditions**:
- 服务器内存使用正常
- 无内存泄漏

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: SEC-NFR-003, PERF-NFR-004  

---

### ST-BNDRY-018-002: Task Timeout Boundary

**Category**: BNDRY  
**Test Type**: Real  
**Priority**: medium  

**Description**:  
验证任务超时参数的各种边界值处理。

**Preconditions**:
1. hevi服务器已启动并运行
2. 用户已认证

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 创建timeout=0的任务: `curl -X POST http://localhost:8080/api/v1/tasks -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" -d '{"name":"Zero Timeout","target_devices":["id1"],"operations":[{"type":"test"}],"timeout":0}'` | 请求发送成功 |
| 2 | 检查响应 | 返回400错误，或使用默认超时 |
| 3 | 创建timeout为负数: `curl -X POST http://localhost:8080/api/v1/tasks -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" -d '{"name":"Negative Timeout","target_devices":["id1"],"operations":[{"type":"test"}],"timeout":-1}'` | 请求发送成功 |
| 4 | 检查响应 | 返回400错误，参数验证失败 |
| 5 | 创建超大timeout（如1年，31536000秒） | 请求发送成功 |
| 6 | 检查响应 | 返回400错误，或timeout被限制为最大值 |
| 7 | 创建timeout为字符串的任务: `curl -X POST http://localhost:8080/api/v1/tasks -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" -d '{"name":"String Timeout","target_devices":["id1"],"operations":[{"type":"test"}],"timeout":"600"}'` | 请求发送成功 |
| 8 | 检查响应 | 类型转换成功或返回400错误 |
| 9 | 验证任务实际执行时的超时行为 | 超时后任务被正确标记为failed |

**Postconditions**:
- 测试任务已清理
- 系统资源已释放

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: TS-FR-005, SEC-NFR-003  

---

### ST-SEC-018-001: Task API Authorization Checks

**Category**: SEC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证任务API的授权检查，确保用户只能操作自己有权限的任务。

**Preconditions**:
1. hevi服务器已启动并运行
2. 有两个用户账户：admin（管理员）和user（普通用户）
3. 每个用户都有有效的JWT令牌
4. admin已创建一些任务

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 使用admin用户创建任务: `curl -X POST http://localhost:8080/api/v1/tasks -H "Authorization: Bearer $ADMIN_TOKEN" -H "Content-Type: application/json" -d '{"name":"Admin Task","target_devices":["id1"],"operations":[{"type":"test"}]}'` | 任务创建成功 |
| 2 | 记录任务ID: `TASK_ID=<task_id>` | 任务ID记录完成 |
| 3 | 使用user用户尝试查询该任务: `curl -X GET "http://localhost:8080/api/v1/tasks/$TASK_ID" -H "Authorization: Bearer $USER_TOKEN"` | 请求发送成功 |
| 4 | 检查响应 | 返回403 Forbidden 或 404 Not Found（如果不暴露存在性） |
| 5 | 使用user用户尝试取消任务: `curl -X POST "http://localhost:8080/api/v1/tasks/$TASK_ID/cancel" -H "Authorization: Bearer $USER_TOKEN"` | 请求发送成功 |
| 6 | 检查响应 | 返回403 Forbidden |
| 7 | 使用user用户创建自己的任务 | 任务创建成功 |
| 8 | 记录user任务ID: `USER_TASK_ID=<task_id>` | 任务ID记录完成 |
| 9 | 使用admin用户查询user的任务 | 返回200（管理员可查看所有任务） |
| 10 | 使用无效令牌访问任务API: `curl -X GET http://localhost:8080/api/v1/tasks -H "Authorization: Bearer invalid_token"` | 返回401 Unauthorized |

**Postconditions**:
- 权限边界正确维护
- 测试任务已清理

**Verification Step Mapping**: verification_step_1, verification_step_3  
**SRS Trace**: AI-FR-005, SEC-NFR-002  

---

### ST-SEC-018-002: Task Definition Validation and Injection Prevention

**Category**: SEC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证任务定义参数的严格验证，防止命令注入和恶意操作。

**Preconditions**:
1. hevi服务器已启动并运行
2. 用户已认证
3. 存在一个test设备

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 在命令操作中尝试注入: `curl -X POST http://localhost:8080/api/v1/tasks -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" -d '{"name":"Injection Test","target_devices":["id1"],"operations":[{"type":"command","command":"; rm -rf /"}]}'` | 请求发送成功 |
| 2 | 检查响应 | 返回400错误，命令被验证拒绝 |
| 3 | 尝试路径遍历在文件操作: `curl -X POST http://localhost:8080/api/v1/tasks -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" -d '{"name":"Path Traversal","target_devices":["id1"],"operations":[{"type":"file_upload","path":"/../../../etc/passwd"}]}'` | 请求发送成功 |
| 4 | 检查响应 | 返回400错误，路径被规范化或拒绝 |
| 5 | 尝试使用无效operation type: `curl -X POST http://localhost:8080/api/v1/tasks -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" -d '{"name":"Invalid Op","target_devices":["id1"],"operations":[{"type":"__proto__","payload":"{}"}]}'` | 请求发送成功 |
| 6 | 检查响应 | 返回400错误，operation type无效 |
| 7 | 尝试原型污染攻击: `curl -X POST http://localhost:8080/api/v1/tasks -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" -d '{"name":"Pollution","target_devices":["id1"],"operations":[{"type":"test"}],"__proto__":{"isAdmin":true}}'` | 请求发送成功 |
| 8 | 检查响应 | 请求正常处理，原型未被污染 |
| 9 | 使用非常大的retry次数: `curl -X POST http://localhost:8080/api/v1/tasks -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" -d '{"name":"Large Retry","target_devices":["id1"],"operations":[{"type":"test"}],"retry_policy":{"max_retries":999999}}'` | 请求发送成功 |
| 10 | 检查响应 | retry次数被限制，或任务创建但被限制 |

**Postconditions**:
- 系统安全未受威胁
- 测试任务已清理

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: SEC-NFR-003, TS-FR-001  

---

## Traceability Matrix

| Case ID | Requirement | Verification Step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-018-001 | TS-FR-001, AI-FR-001 | verification_step_1 | PENDING |
| ST-FUNC-018-002 | TS-FR-003, AI-FR-003 | verification_step_2 | PENDING |
| ST-FUNC-018-003 | TS-FR-005, AI-FR-001 | verification_step_3 | PENDING |
| ST-BNDRY-018-001 | SEC-NFR-003, PERF-NFR-004 | verification_step_1 | PENDING |
| ST-BNDRY-018-002 | TS-FR-005, SEC-NFR-003 | verification_step_1 | PENDING |
| ST-SEC-018-001 | AI-FR-005, SEC-NFR-002 | verification_step_1,3 | PENDING |
| ST-SEC-018-002 | SEC-NFR-003, TS-FR-001 | verification_step_1 | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Category | Execution Date | Executor | Status | Notes |
|---------|----------|----------------|----------|--------|-------|
| ST-FUNC-018-001 | FUNC | - | - | NOT_EXECUTED | - |
| ST-FUNC-018-002 | FUNC | - | - | NOT_EXECUTED | - |
| ST-FUNC-018-003 | FUNC | - | - | NOT_EXECUTED | - |
| ST-BNDRY-018-001 | BNDRY | - | - | NOT_EXECUTED | - |
| ST-BNDRY-018-002 | BNDRY | - | - | NOT_EXECUTED | - |
| ST-SEC-018-001 | SEC | - | - | NOT_EXECUTED | - |
| ST-SEC-018-002 | SEC | - | - | NOT_EXECUTED | - |

---

## Notes

### Environment Setup
- Base URL: `http://localhost:8080`
- API Version: v1
- Authentication: JWT Bearer token
- SSE Endpoint: `/api/v1/tasks/{id}/progress`

### Test Dependencies
- Feature #16 (REST API Foundation) - 基础API功能
- Feature #10 (Task Management - Task Definition) - 任务定义功能
- Feature #11 (Task Management - Task Status) - 任务状态功能
- Feature #12 (Task Management - Retry) - 任务重试功能

### Prerequisites
- 需要可连接的测试设备用于创建真实任务
- 准备长时间运行的任务类型用于SSE测试（如诊断任务）
- 准备会失败的子任务用于重试测试

### Sample Commands
```bash
# 创建任务
TASK_ID=$(curl -X POST http://localhost:8080/api/v1/tasks \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Test Task",
    "description": "System test task",
    "target_devices": ["device-001"],
    "operations": [{"type": "diagnostics"}],
    "timeout": 300
  }' | jq -r '.id')

# 获取任务进度SSE
curl -N -H "Accept: text/event-stream" \
  -H "Authorization: Bearer $TOKEN" \
  http://localhost:8080/api/v1/tasks/$TASK_ID/progress

# 重试失败子任务
curl -X POST http://localhost:8080/api/v1/tasks/$TASK_ID/retry \
  -H "Authorization: Bearer $TOKEN"
```

---

*Document generated according to ISO/IEC/IEEE 29119-3 standard*
