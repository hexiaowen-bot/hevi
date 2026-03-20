# Feature #17: Device REST API - System Test Cases

**Feature ID**: 17  
**Feature Title**: Device REST API  
**Category**: api  
**Priority**: high  
**Date**: 2025-03-20  
**Standard**: ISO/IEC/IEEE 29119-3  
**Related Requirements**: DM-FR-001, DM-FR-002, DM-FR-003, DM-FR-006, AI-FR-001, AI-FR-005, IFR-COM-001, PERF-NFR-002  

---

## Test Case Summary

| Category | Count | Description |
|----------|-------|-------------|
| FUNC (Functional) | 3 | Happy path and error path testing |
| BNDRY (Boundary) | 2 | Edge cases, pagination, limits |
| SEC (Security) | 2 | Auth, authorization, injection |
| **Total** | **7** | |

---

## Test Cases

### ST-FUNC-017-001: List Devices Returns Paginated Results

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证GET /api/v1/devices返回分页的设备列表，包含设备状态和元数据。

**Preconditions**:
1. hevi服务器已启动并运行
2. 数据库中已存在至少20个设备记录
3. 用户已认证并持有有效的JWT令牌
4. 设备具有不同的状态（online, offline, busy）

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 发送GET请求获取设备列表: `curl -X GET "http://localhost:8080/api/v1/devices" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 2 | 检查HTTP响应状态码 | 状态码为200 OK |
| 3 | 检查响应Content-Type头 | Content-Type为 `application/json` |
| 4 | 验证响应体包含分页信息 | 包含 `data`, `pagination` 字段 |
| 5 | 检查pagination字段 | 包含 `page`, `per_page`, `total`, `total_pages` |
| 6 | 验证默认分页参数 | 默认 `page=1`, `per_page=20` |
| 7 | 检查data数组中的设备对象 | 每个设备包含 `id`, `name`, `ip_address`, `status`, `device_type`, `firmware_version`, `last_seen` |
| 8 | 验证状态字段值为枚举值之一 | `online`, `offline`, `busy`, `error` |
| 9 | 发送带分页参数的请求: `curl -X GET "http://localhost:8080/api/v1/devices?page=2&per_page=10" -H "Authorization: Bearer $TOKEN"` | 请求成功 |
| 10 | 验证返回正确页码的数据 | 返回第2页，每页10条记录 |

**Postconditions**:
- 设备列表数据保持不变
- 分页状态正确重置

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: DM-FR-001, DM-FR-003, AI-FR-001  

---

### ST-FUNC-017-002: Get Device Details by ID

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证GET /api/v1/devices/{id}返回指定设备的详细信息，包括连接信息。

**Preconditions**:
1. hevi服务器已启动并运行
2. 存在一个已知ID的设备（如 `device-001`）
3. 该设备已连接且有完整的元数据
4. 用户已认证

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 获取已知设备ID: `DEVICE_ID="550e8400-e29b-41d4-a716-446655440001"` | 设备ID准备完成 |
| 2 | 发送GET请求获取设备详情: `curl -X GET "http://localhost:8080/api/v1/devices/$DEVICE_ID" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 3 | 检查HTTP响应状态码 | 状态码为200 OK |
| 4 | 验证响应体包含基本设备信息 | 包含 `id`, `name`, `ip_address`, `mac_address`, `device_type` |
| 5 | 验证响应体包含状态信息 | 包含 `status`, `last_seen`, `created_at`, `updated_at` |
| 6 | 验证响应体包含固件信息 | 包含 `firmware_version` |
| 7 | 验证响应体包含连接信息 | 如果设备在线，包含 `connection_info` 字段 |
| 8 | 验证响应体包含配置信息 | 包含 `config` 对象（可能为空） |
| 9 | 发送请求获取不存在的设备: `curl -X GET "http://localhost:8080/api/v1/devices/invalid-id" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 10 | 检查404响应 | 状态码为404 Not Found，包含错误消息 |

**Postconditions**:
- 设备数据保持不变
- 无异常状态产生

**Verification Step Mapping**: verification_step_2  
**SRS Trace**: DM-FR-002, DM-FR-003, AI-FR-001  

---

### ST-FUNC-017-003: Execute Command on Device

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证POST /api/v1/devices/{id}/execute能够在指定设备上执行命令并返回输出。

**Preconditions**:
1. hevi服务器已启动并运行
2. 存在一个已连接的设备（在线状态）
3. 用户具有管理员角色权限
4. 设备支持命令执行

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 获取一个在线设备ID: `DEVICE_ID=$(curl -s -H "Authorization: Bearer $TOKEN" http://localhost:8080/api/v1/devices?status=online | jq -r '.data[0].id')` | 获取设备ID成功 |
| 2 | 构造命令执行请求体: `{"command": "echo 'Hello from hevi'", "timeout": 30}` | 请求体构造完成 |
| 3 | 发送POST请求执行命令: `curl -X POST "http://localhost:8080/api/v1/devices/$DEVICE_ID/execute" -H "Content-Type: application/json" -H "Authorization: Bearer $TOKEN" -d '{"command": "echo '"'"'Hello from hevi'"'"'", "timeout": 30}'` | 请求发送成功 |
| 4 | 检查HTTP响应状态码 | 状态码为200 OK |
| 5 | 验证响应体包含执行结果 | 包含 `stdout`, `stderr`, `exit_code` |
| 6 | 验证stdout包含预期输出 | `stdout` 包含 "Hello from hevi" |
| 7 | 验证exit_code为0 | 命令成功执行 |
| 8 | 验证响应包含执行时间信息 | 包含 `execution_time_ms` |
| 9 | 使用无权限用户（非管理员）发送相同请求 | 请求发送成功 |
| 10 | 检查403响应 | 状态码为403 Forbidden，提示权限不足 |

**Postconditions**:
- 设备保持在线状态
- 命令执行记录已保存
- 无残留进程

**Verification Step Mapping**: verification_step_3  
**SRS Trace**: DM-FR-006, AI-FR-005  

---

### ST-BNDRY-017-001: Pagination Boundary Tests

**Category**: BNDRY  
**Test Type**: Real  
**Priority**: medium  

**Description**:  
验证分页功能的边界条件处理，包括空结果、超出范围页码、最大页大小等。

**Preconditions**:
1. hevi服务器已启动并运行
2. 用户已认证
3. 清楚数据库中的设备数量

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 请求page=0（无效页码）: `curl -X GET "http://localhost:8080/api/v1/devices?page=0" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 2 | 检查响应处理 | 返回page=1的数据，或返回400错误 |
| 3 | 请求极大的页码（如page=9999）: `curl -X GET "http://localhost:8080/api/v1/devices?page=9999" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 4 | 检查响应 | 返回空数组 `data: []`，pagination显示正确的total_pages |
| 5 | 请求per_page=1（最小值）: `curl -X GET "http://localhost:8080/api/v1/devices?per_page=1" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 6 | 验证返回1条记录 | `data` 数组长度为1 |
| 7 | 请求极大的per_page（如per_page=1000）: `curl -X GET "http://localhost:8080/api/v1/devices?per_page=1000" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 8 | 验证返回限制后的数量 | 返回数量不超过系统允许的最大值（如100） |
| 9 | 使用负数参数: `curl -X GET "http://localhost:8080/api/v1/devices?page=-1" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 10 | 检查错误响应 | 返回400错误，包含参数验证失败信息 |

**Postconditions**:
- 服务器保持稳定
- 数据完整性未受影响

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: AI-FR-001  

---

### ST-BNDRY-017-002: Device ID Format Validation

**Category**: BNDRY  
**Test Type**: Real  
**Priority**: medium  

**Description**:  
验证各种格式的设备ID输入处理，包括有效UUID、无效格式、特殊字符等。

**Preconditions**:
1. hevi服务器已启动并运行
2. 用户已认证
3. 存在一个有效的设备ID

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 使用有效UUID格式请求: `curl -X GET "http://localhost:8080/api/v1/devices/550e8400-e29b-41d4-a716-446655440001" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 2 | 验证正常响应 | 返回200或404（如果设备不存在） |
| 3 | 使用无效UUID格式: `curl -X GET "http://localhost:8080/api/v1/devices/not-a-uuid" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 4 | 检查验证错误 | 返回400 Bad Request，提示ID格式无效 |
| 5 | 使用超长ID（>255字符）: `curl -X GET "http://localhost:8080/api/v1/devices/$(python3 -c "print('a'*300)"))" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 6 | 检查处理结果 | 返回400或截断处理 |
| 7 | 使用包含特殊字符的ID: `curl -X GET "http://localhost:8080/api/v1/devices/test%3Cscript%3Ealert(1)%3C%2Fscript%3E" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 8 | 验证无XSS漏洞 | 响应内容被正确编码，无脚本执行 |
| 9 | 使用空ID: `curl -X GET "http://localhost:8080/api/v1/devices/" -H "Authorization: Bearer $TOKEN"` | 请求可能路由到列表端点 |
| 10 | 验证正确处理 | 如果匹配列表端点，返回设备列表 |

**Postconditions**:
- 无安全漏洞产生
- 服务器保持稳定

**Verification Step Mapping**: verification_step_2  
**SRS Trace**: SEC-NFR-003, AI-FR-001  

---

### ST-SEC-017-001: Device API Authentication Required

**Category**: SEC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证设备API端点需要有效认证，未认证请求被拒绝。

**Preconditions**:
1. hevi服务器已启动并运行
2. 认证中间件已启用

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 不带Authorization头请求设备列表: `curl -X GET http://localhost:8080/api/v1/devices` | 请求发送成功 |
| 2 | 检查响应状态码 | 状态码为401 Unauthorized |
| 3 | 检查WWW-Authenticate头 | 头信息存在，指示Bearer Token认证 |
| 4 | 使用无效Token: `curl -X GET http://localhost:8080/api/v1/devices -H "Authorization: Bearer invalid_token"` | 请求发送成功 |
| 5 | 检查响应状态码 | 状态码为401 Unauthorized |
| 6 | 使用过期Token: `curl -X GET http://localhost:8080/api/v1/devices -H "Authorization: Bearer eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9..."` | 请求发送成功 |
| 7 | 检查响应状态码 | 状态码为401 Unauthorized |
| 8 | 使用错误的Authorization格式: `curl -X GET http://localhost:8080/api/v1/devices -H "Authorization: Basic dXNlcjpwYXNz"` | 请求发送成功 |
| 9 | 检查响应状态码 | 状态码为401，或不支持Basic认证 |
| 10 | 验证错误响应不包含敏感信息 | 无内部实现细节泄露 |

**Postconditions**:
- 认证状态正确维护
- 无未授权访问

**Verification Step Mapping**: verification_step_1, verification_step_2, verification_step_3  
**SRS Trace**: AI-FR-005, SEC-NFR-002  

---

### ST-SEC-017-002: SQL Injection Prevention in Device Queries

**Category**: SEC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证设备API参数正确处理，防止SQL注入攻击。

**Preconditions**:
1. hevi服务器已启动并运行
2. 用户已认证
3. API支持查询参数（如filter, search）

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 在查询参数中尝试SQL注入: `curl -X GET "http://localhost:8080/api/v1/devices?name=' OR '1'='1" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 2 | 检查响应 | 返回正常设备列表或空结果，无数据泄露 |
| 3 | 尝试联合查询注入: `curl -X GET "http://localhost:8080/api/v1/devices?name=' UNION SELECT * FROM users--" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 4 | 验证响应安全 | 不返回用户表数据，返回400或空结果 |
| 5 | 尝试时间延迟注入: `curl -X GET "http://localhost:8080/api/v1/devices?name='; SELECT pg_sleep(5)--" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 6 | 检查响应时间 | 响应正常（<200ms），无延迟 |
| 7 | 在排序参数中尝试注入: `curl -X GET "http://localhost:8080/api/v1/devices?sort=name; DROP TABLE devices--" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 8 | 验证数据完整性 | devices表仍然存在，数据未受影响 |
| 9 | 尝试堆叠查询: `curl -X GET "http://localhost:8080/api/v1/devices?id=1; INSERT INTO audit_log VALUES ('hacked')--" -H "Authorization: Bearer $TOKEN"` | 请求发送成功 |
| 10 | 验证无未授权操作 | audit_log未被恶意插入记录 |

**Postconditions**:
- 数据库完整性未受损
- 无数据泄露
- 服务器保持稳定

**Verification Step Mapping**: verification_step_1, verification_step_2  
**SRS Trace**: SEC-NFR-003  

---

## Traceability Matrix

| Case ID | Requirement | Verification Step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-017-001 | DM-FR-001, DM-FR-003, AI-FR-001 | verification_step_1 | PENDING |
| ST-FUNC-017-002 | DM-FR-002, DM-FR-003, AI-FR-001 | verification_step_2 | PENDING |
| ST-FUNC-017-003 | DM-FR-006, AI-FR-005 | verification_step_3 | PENDING |
| ST-BNDRY-017-001 | AI-FR-001 | verification_step_1 | PENDING |
| ST-BNDRY-017-002 | SEC-NFR-003, AI-FR-001 | verification_step_2 | PENDING |
| ST-SEC-017-001 | AI-FR-005, SEC-NFR-002 | verification_step_1,2,3 | PENDING |
| ST-SEC-017-002 | SEC-NFR-003 | verification_step_1,2 | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Category | Execution Date | Executor | Status | Notes |
|---------|----------|----------------|----------|--------|-------|
| ST-FUNC-017-001 | FUNC | - | - | NOT_EXECUTED | - |
| ST-FUNC-017-002 | FUNC | - | - | NOT_EXECUTED | - |
| ST-FUNC-017-003 | FUNC | - | - | NOT_EXECUTED | - |
| ST-BNDRY-017-001 | BNDRY | - | - | NOT_EXECUTED | - |
| ST-BNDRY-017-002 | BNDRY | - | - | NOT_EXECUTED | - |
| ST-SEC-017-001 | SEC | - | - | NOT_EXECUTED | - |
| ST-SEC-017-002 | SEC | - | - | NOT_EXECUTED | - |

---

## Notes

### Environment Setup
- Base URL: `http://localhost:8080`
- API Version: v1
- Authentication: JWT Bearer token

### Test Dependencies
- Feature #16 (REST API Foundation) - 基础API功能必须可用
- Feature #4 (Device Management - Connection) - 设备连接功能
- Feature #5 (Device Management - Configuration) - 设备配置功能
- Feature #7 (Device Management - Grouping) - 设备分组功能

### Prerequisites
- 测试前确保数据库中有足够的测试设备数据
- 确保至少有一个设备处于online状态用于命令执行测试
- 准备一个具有管理员角色的用户和一个普通角色用户

### Sample Commands
```bash
# 获取Token
TOKEN=$(curl -X POST http://localhost:8080/api/v1/auth/login -H "Content-Type: application/json" -d '{"username":"admin","password":"admin"}' | jq -r '.token')

# 列出设备
curl -X GET http://localhost:8080/api/v1/devices -H "Authorization: Bearer $TOKEN"

# 获取设备详情
curl -X GET http://localhost:8080/api/v1/devices/{id} -H "Authorization: Bearer $TOKEN"

# 执行命令
curl -X POST http://localhost:8080/api/v1/devices/{id}/execute -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" -d '{"command":"uptime"}'
```

---

*Document generated according to ISO/IEC/IEEE 29119-3 standard*
