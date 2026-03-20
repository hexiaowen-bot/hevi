# Feature #16: REST API Foundation - System Test Cases

**Feature ID**: 16  
**Feature Title**: REST API Foundation  
**Category**: api  
**Priority**: high  
**Date**: 2025-03-20  
**Standard**: ISO/IEC/IEEE 29119-3  
**Related Requirements**: AI-FR-001, IFR-COM-001, PERF-NFR-002, SEC-NFR-001, MAINT-NFR-003  

---

## Test Case Summary

| Category | Count | Description |
|----------|-------|-------------|
| FUNC (Functional) | 3 | Happy path and error path testing |
| BNDRY (Boundary) | 2 | Edge cases, limits, boundary values |
| SEC (Security) | 2 | Authentication, authorization, input validation |
| **Total** | **7** | |

---

## Test Cases

### ST-FUNC-016-001: Health Check Endpoint Returns 200 OK

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证系统健康检查端点正常响应，返回状态200和健康的JSON响应。

**Preconditions**:
1. hevi服务器已启动并运行
2. API服务监听在默认端口8080
3. 数据库连接正常
4. 所有核心服务已初始化完成

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 发送GET请求到 `/health` | 请求成功发送 |
| 2 | 使用curl命令: `curl -X GET http://localhost:8080/health -H "Accept: application/json"` | 命令执行成功 |
| 3 | 检查HTTP响应状态码 | 状态码为200 OK |
| 4 | 检查响应Content-Type头 | Content-Type为 `application/json` |
| 5 | 检查响应体JSON结构 | 包含字段 `{"status": "healthy"}` |
| 6 | 验证响应时间 | 响应时间 < 200ms |

**Postconditions**:
- 系统保持正常运行状态
- 健康检查端点持续可用
- 无错误日志生成

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: AI-FR-001, MAINT-NFR-003  

---

### ST-FUNC-016-002: Invalid JSON Request Returns 400 Bad Request

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证当请求体包含无效JSON时，API返回400错误状态码和详细的错误信息。

**Preconditions**:
1. hevi服务器已启动并运行
2. API服务可用
3. 用户已认证并持有有效的JWT令牌

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 构造包含无效JSON的请求体: `{invalid json` | 请求体准备完成 |
| 2 | 发送POST请求到 `/api/v1/tasks` 并携带无效JSON: `curl -X POST http://localhost:8080/api/v1/tasks -H "Content-Type: application/json" -H "Authorization: Bearer $TOKEN" -d '{invalid json'` | 请求发送成功 |
| 3 | 检查HTTP响应状态码 | 状态码为400 Bad Request |
| 4 | 检查响应Content-Type头 | Content-Type为 `application/json` |
| 5 | 检查响应体错误信息 | 包含字段 `error` 和描述性错误消息，如 "Invalid JSON format" |
| 6 | 验证错误消息包含位置信息 | 错误消息包含JSON解析失败的行号/位置 |
| 7 | 验证响应结构符合API错误规范 | 包含 `error`, `message`, `timestamp` 字段 |

**Postconditions**:
- 服务器保持稳定运行
- 无效请求不会导致服务器异常
- 错误日志记录请求详情

**Verification Step Mapping**: verification_step_2  
**SRS Trace**: AI-FR-001, SEC-NFR-003  

---

### ST-FUNC-016-003: CORS Headers Allow Web Frontend Origin

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证API响应包含正确的CORS头，允许Web前端跨域访问。

**Preconditions**:
1. hevi服务器已启动并运行
2. CORS配置已启用，允许前端来源 `http://localhost:3000`
3. Web前端服务可访问

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 发送预检OPTIONS请求: `curl -X OPTIONS http://localhost:8080/api/v1/devices -H "Origin: http://localhost:3000" -H "Access-Control-Request-Method: GET" -H "Access-Control-Request-Headers: Authorization, Content-Type"` | 请求发送成功 |
| 2 | 检查响应状态码 | 状态码为204 No Content 或 200 OK |
| 3 | 检查Access-Control-Allow-Origin头 | 值为 `http://localhost:3000` 或 `*` |
| 4 | 检查Access-Control-Allow-Methods头 | 包含 GET, POST, PUT, DELETE, PATCH |
| 5 | 检查Access-Control-Allow-Headers头 | 包含 Authorization, Content-Type |
| 6 | 发送实际GET请求并检查CORS头: `curl -X GET http://localhost:8080/api/v1/devices -H "Origin: http://localhost:3000" -H "Authorization: Bearer $TOKEN"` | 请求成功 |
| 7 | 验证响应包含Access-Control-Allow-Origin头 | 头信息存在且值正确 |

**Postconditions**:
- CORS配置保持不变
- 后续跨域请求可正常处理

**Verification Step Mapping**: verification_step_3  
**SRS Trace**: AI-FR-001, IFR-COM-001  

---

### ST-BNDRY-016-001: Health Check Under High Load

**Category**: BNDRY  
**Test Type**: Real  
**Priority**: medium  

**Description**:  
验证在高并发负载下，健康检查端点仍能正常响应。

**Preconditions**:
1. hevi服务器已启动并运行
2. 系统正在处理大量并发请求（模拟100个并发API请求）
3. 资源监控工具已准备就绪

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 启动负载生成器模拟100个并发请求到 `/api/v1/devices` | 负载生成器运行中 |
| 2 | 在高负载期间发送健康检查请求: `curl -X GET http://localhost:8080/health` | 请求发送成功 |
| 3 | 检查健康检查响应状态码 | 状态码为200 OK |
| 4 | 检查健康检查响应时间 | 响应时间 < 500ms（高负载容忍） |
| 5 | 验证响应体状态字段 | `status` 为 `healthy` |
| 6 | 重复步骤2-5共10次，记录响应时间分布 | 所有请求均成功，P95响应时间 < 500ms |
| 7 | 检查系统资源使用情况 | CPU和内存使用在合理范围内 |

**Postconditions**:
- 系统从负载中恢复
- 所有服务保持正常运行
- 无资源泄漏

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: PERF-NFR-002, REL-NFR-001  

---

### ST-BNDRY-016-002: Empty Request Body Handling

**Category**: BNDRY  
**Test Type**: Real  
**Priority**: medium  

**Description**:  
验证API对空请求体的处理行为，确保返回适当的错误信息。

**Preconditions**:
1. hevi服务器已启动并运行
2. API端点需要请求体
3. 用户已认证

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 发送Content-Length为0的POST请求: `curl -X POST http://localhost:8080/api/v1/tasks -H "Content-Type: application/json" -H "Authorization: Bearer $TOKEN" -H "Content-Length: 0"` | 请求发送成功 |
| 2 | 检查HTTP响应状态码 | 状态码为400 Bad Request |
| 3 | 检查响应错误信息 | 包含 "Request body is required" 或类似消息 |
| 4 | 发送无Content-Type头的空请求: `curl -X POST http://localhost:8080/api/v1/tasks -H "Authorization: Bearer $TOKEN" -d ''` | 请求发送成功 |
| 5 | 检查响应状态码 | 状态码为400 Bad Request 或 415 Unsupported Media Type |
| 6 | 发送带有Content-Type但无内容的请求: `curl -X POST http://localhost:8080/api/v1/tasks -H "Content-Type: application/json" -H "Authorization: Bearer $TOKEN" -d ''` | 请求发送成功 |
| 7 | 验证返回明确的错误提示 | 提示请求体缺失或无效 |

**Postconditions**:
- 服务器保持稳定
- 空请求不会导致未处理异常

**Verification Step Mapping**: verification_step_2  
**SRS Trace**: SEC-NFR-003  

---

### ST-SEC-016-001: API Rate Limiting Enforcement

**Category**: SEC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证API速率限制机制正常工作，防止滥用和DoS攻击。

**Preconditions**:
1. hevi服务器已启动并运行
2. 速率限制已配置（例如：每分钟100请求）
3. 监控工具已就绪

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 发送正常请求到 `/api/v1/devices`，记录响应头 | 请求成功，状态码200 |
| 2 | 检查响应头中的RateLimit信息 | 包含 `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset` |
| 3 | 快速连续发送超过限制数量的请求（如120次/分钟） | 批量请求发送完成 |
| 4 | 检查前100个请求的状态码 | 状态码为200 OK |
| 5 | 检查超出限制后的请求状态码 | 状态码为429 Too Many Requests |
| 6 | 检查429响应的Retry-After头 | 头信息存在且值为合理的秒数 |
| 7 | 等待Retry-After指定的时间后再次请求 | 请求成功，状态码200 |
| 8 | 验证速率限制计数器已重置 | X-RateLimit-Remaining 恢复为最大值 |

**Postconditions**:
- 速率限制计数器正确重置
- 系统保持安全状态
- 无服务降级

**Verification Step Mapping**: verification_step_2  
**SRS Trace**: SEC-NFR-002, PERF-NFR-003  

---

### ST-SEC-016-002: Invalid HTTP Method Handling

**Category**: SEC  
**Test Type**: Real  
**Priority**: medium  

**Description**:  
验证API对不支持的HTTP方法返回适当的错误响应，避免信息泄露。

**Preconditions**:
1. hevi服务器已启动并运行
2. 存在只支持特定方法的端点（如只支持GET的/health）

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 对 `/health` 端点发送POST请求: `curl -X POST http://localhost:8080/health -d '{"test": "data"}'` | 请求发送成功 |
| 2 | 检查HTTP响应状态码 | 状态码为405 Method Not Allowed |
| 3 | 检查Allow响应头 | 包含允许的HTTP方法列表（如 GET, HEAD） |
| 4 | 对 `/health` 发送DELETE请求: `curl -X DELETE http://localhost:8080/health` | 请求发送成功 |
| 5 | 检查响应状态码 | 状态码为405 Method Not Allowed |
| 6 | 对 `/health` 发送TRACE请求: `curl -X TRACE http://localhost:8080/health` | 请求发送成功 |
| 7 | 检查响应状态码 | 状态码为405 或 501，不返回服务器内部信息 |
| 8 | 验证响应不包含敏感信息 | 无堆栈跟踪、数据库信息等内部细节 |

**Postconditions**:
- 服务器保持稳定
- 无安全信息泄露

**Verification Step Mapping**: verification_step_2  
**SRS Trace**: SEC-NFR-003, SEC-NFR-002  

---

## Traceability Matrix

| Case ID | Requirement | Verification Step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-016-001 | AI-FR-001, MAINT-NFR-003 | verification_step_1 | PENDING |
| ST-FUNC-016-001 | PERF-NFR-002 | verification_step_1 | PENDING |
| ST-FUNC-016-002 | AI-FR-001, SEC-NFR-003 | verification_step_2 | PENDING |
| ST-FUNC-016-003 | AI-FR-001, IFR-COM-001 | verification_step_3 | PENDING |
| ST-FUNC-016-003 | SEC-NFR-001 | verification_step_3 | PENDING |
| ST-BNDRY-016-001 | PERF-NFR-002, REL-NFR-001 | verification_step_1 | PENDING |
| ST-BNDRY-016-002 | SEC-NFR-003 | verification_step_2 | PENDING |
| ST-SEC-016-001 | SEC-NFR-002, PERF-NFR-003 | verification_step_2 | PENDING |
| ST-SEC-016-002 | SEC-NFR-003, SEC-NFR-002 | verification_step_2 | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Category | Execution Date | Executor | Status | Notes |
|---------|----------|----------------|----------|--------|-------|
| ST-FUNC-016-001 | FUNC | - | - | NOT_EXECUTED | - |
| ST-FUNC-016-002 | FUNC | - | - | NOT_EXECUTED | - |
| ST-FUNC-016-003 | FUNC | - | - | NOT_EXECUTED | - |
| ST-BNDRY-016-001 | BNDRY | - | - | NOT_EXECUTED | - |
| ST-BNDRY-016-002 | BNDRY | - | - | NOT_EXECUTED | - |
| ST-SEC-016-001 | SEC | - | - | NOT_EXECUTED | - |
| ST-SEC-016-002 | SEC | - | - | NOT_EXECUTED | - |

---

## Notes

### Environment Setup
- Base URL: `http://localhost:8080`
- Authentication: JWT Bearer token required for protected endpoints
- CORS Origins: `http://localhost:3000` (frontend development server)

### Test Dependencies
- Feature #1 (Device Discovery) - 基础服务必须可用

### Known Limitations
- 健康检查端点在数据库不可用时可能返回503
- CORS配置可能需要根据实际部署调整

---

*Document generated according to ISO/IEC/IEEE 29119-3 standard*
