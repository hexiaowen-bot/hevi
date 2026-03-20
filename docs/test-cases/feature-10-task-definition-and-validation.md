# 测试用例集: Task Definition and Validation

**Feature ID**: 10
**关联需求**: TS-FR-001 (任务创建与定义), TS-FR-004 (任务依赖管理), DM-FR-002 (设备连接与认证), DM-FR-003 (设备状态监控), DM-FR-007 (设备分组管理)
**日期**: 2025-03-20
**测试标准**: ISO/IEC/IEEE 29119-3
**模板版本**: 1.0

---

## 摘要

| 类别 | 用例数 |
|------|--------|
| functional | 3 |
| boundary | 3 |
| ui | 0 |
| security | 1 |
| accessibility | 0 |
| performance | 0 |
| **合计** | **7** |

---

### 用例编号

ST-FUNC-010-001

### 关联需求

TS-FR-001 (任务创建与定义), DM-FR-003 (设备状态监控)

### 测试目标

验证有效的任务定义能够成功创建任务实体，并分配唯一ID和Pending状态

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中已存在至少3个在线设备(device-001, device-002, device-003)
- 设备状态均为"online"

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 发送POST请求到 `/api/v1/tasks`，请求体包含：`{"name": "Firmware Upgrade Task", "description": "Upgrade firmware on target devices", "target_devices": ["device-001", "device-002", "device-003"], "operations": [{"type": "firmware_upgrade", "version": "1.2.0"}], "timeout": 600}` | 服务端返回201状态码，响应体包含生成的task_id |
| 2 | 解析响应体，提取返回的task_id | task_id为有效的UUID格式字符串 |
| 3 | 发送GET请求到 `/api/v1/tasks/{task_id}`查询任务详情 | 返回200状态码，任务详情中status字段值为"Pending" |
| 4 | 检查响应中的created_at和updated_at字段 | 两个时间戳应为当前时间（误差<5秒） |

### 验证点

- 任务创建接口返回201状态码
- 返回的task_id符合UUID v4格式（xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx）
- 任务初始状态为"Pending"
- created_at和updated_at字段存在且格式正确

### 后置检查

- 任务数据已持久化到数据库
- 子任务已根据目标设备数量自动生成（3个子任务）

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-FUNC-010-002

### 关联需求

TS-FR-001 (任务创建与定义), DM-FR-002 (设备连接与认证), DM-FR-003 (设备状态监控)

### 测试目标

验证任务定义中包含不存在的设备ID时，验证应失败并返回清晰错误信息

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中仅存在设备device-001和device-002
- 设备device-999不存在

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 发送POST请求到 `/api/v1/tasks`，请求体包含：`{"name": "Invalid Task", "target_devices": ["device-001", "device-999"], "operations": [{"type": "command", "command": "reboot"}]}` | 服务端返回400状态码 |
| 2 | 解析响应体中的错误信息 | 错误信息应明确指出"device-999"设备不存在 |
| 3 | 查询数据库确认没有创建新任务 | 数据库中不存在name为"Invalid Task"的任务记录 |

### 验证点

- 返回400 Bad Request状态码
- 错误响应体包含清晰的错误消息，指出具体哪个设备ID不存在
- 数据库中未创建任何任务记录
- 未生成任何子任务

### 后置检查

- 无需清理

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-FUNC-010-003

### 关联需求

TS-FR-004 (任务依赖管理)

### 测试目标

验证任务定义中包含循环依赖时，验证应失败并返回清晰错误信息

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中已存在任务task-A、task-B、task-C
- task-A的dependencies包含task-B的ID
- task-B的dependencies包含task-C的ID

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 发送POST请求到 `/api/v1/tasks`，创建任务task-C，dependencies包含task-A的ID（形成循环：A→B→C→A） | 服务端返回400状态码 |
| 2 | 解析响应体中的错误信息 | 错误信息应明确指出检测到循环依赖 |
| 3 | 错误信息应包含循环路径的描述 | 错误消息包含涉及的task ID（如"Circular dependency detected: task-A → task-B → task-C → task-A"） |
| 4 | 查询数据库确认task-C未创建 | 数据库中不存在刚提交的任务记录 |

### 验证点

- 返回400 Bad Request状态码
- 错误响应体明确指出存在循环依赖
- 错误消息包含循环路径的具体task ID链
- 数据库中未创建会导致循环依赖的任务

### 后置检查

- 无需清理

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-BNDRY-010-001

### 关联需求

TS-FR-001 (任务创建与定义), DM-FR-003 (设备状态监控)

### 测试目标

验证任务定义中包含离线设备时，验证应失败

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在device-001（online）和device-002（offline）

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 发送POST请求到 `/api/v1/tasks`，请求体包含：`{"name": "Task With Offline Device", "target_devices": ["device-001", "device-002"], "operations": [{"type": "command", "command": "ls"}]}` | 服务端返回400状态码 |
| 2 | 解析响应体中的错误信息 | 错误信息应明确指出"device-002"设备不在线 |
| 3 | 验证错误消息格式 | 错误消息格式为JSON，包含`error.code`和`error.message`字段 |

### 验证点

- 返回400 Bad Request状态码
- 错误响应体明确指出设备离线状态
- 错误消息包含具体离线的设备ID
- 数据库中未创建任务

### 后置检查

- 无需清理

### 元数据

- **优先级**: High
- **类别**: boundary
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-BNDRY-010-002

### 关联需求

TS-FR-001 (任务创建与定义)

### 测试目标

验证边界情况：空任务名称、空目标设备列表、超长任务名称的处理

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少1个在线设备

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 发送POST请求，name为空字符串`""` | 返回400状态码，错误提示name不能为空 |
| 2 | 发送POST请求，target_devices为空数组`[]` | 返回400状态码，错误提示至少需要1个目标设备 |
| 3 | 发送POST请求，name为201个字符的字符串（超过最大长度200） | 返回400状态码，错误提示name长度超限 |
| 4 | 发送POST请求，description为1001个字符的字符串（超过最大长度1000） | 返回400状态码，错误提示description长度超限 |

### 验证点

- 空任务名称返回400错误
- 空目标设备列表返回400错误
- 超长任务名称（>200字符）返回400错误
- 超长描述（>1000字符）返回400错误
- 所有错误响应都包含清晰的错误消息

### 后置检查

- 验证上述无效请求均未在数据库中创建任务记录

### 元数据

- **优先级**: High
- **类别**: boundary
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-BNDRY-010-003

### 关联需求

TS-FR-004 (任务依赖管理)

### 测试目标

验证边界情况：任务依赖不存在的任务ID、任务依赖自身、过多依赖层级

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在task-001（有效任务）
- 任务task-999不存在

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 发送POST请求，dependencies包含不存在的任务ID `"task-999"` | 返回400状态码，错误提示依赖的任务不存在 |
| 2 | 发送POST请求，dependencies包含自身的ID（self-dependency） | 返回400状态码，错误提示任务不能依赖自身 |
| 3 | 发送POST请求，dependencies包含超过50个任务ID（假设最大依赖数为50） | 返回400状态码，错误提示依赖数量超过限制 |

### 验证点

- 依赖不存在的任务返回400错误
- 任务自依赖返回400错误
- 超过最大依赖数量返回400错误
- 所有错误消息清晰说明具体违规内容

### 后置检查

- 验证上述无效请求均未在数据库中创建任务记录

### 元数据

- **优先级**: High
- **类别**: boundary
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-SEC-010-001

### 关联需求

TS-FR-001 (任务创建与定义), SEC-NFR-003 (输入验证)

### 测试目标

验证任务定义接口对恶意输入的防护（SQL注入、命令注入、XSS）

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少1个在线设备

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 发送POST请求，name字段包含SQL注入尝试：`' OR '1'='1` | 返回400或创建成功，但name字段被正确转义存储 |
| 2 | 发送POST请求，description字段包含XSS尝试：`<script>alert('xss')</script>` | 创建成功，但description中的HTML标签被转义或过滤 |
| 3 | 发送POST请求，operation.command包含命令注入尝试：`reboot; rm -rf /` | 返回400状态码，拒绝包含危险字符的命令 |
| 4 | 查询数据库验证存储的内容 | 数据库中存储的是转义后的内容，无安全风险 |

### 验证点

- SQL注入尝试被防御，不会执行恶意SQL
- XSS攻击向量被转义，不会执行脚本
- 命令注入尝试被拦截
- 数据库存储的是净化后的内容

### 后置检查

- 删除测试创建的任务记录

### 元数据

- **优先级**: Medium
- **类别**: security
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

## 可追溯矩阵

| 用例 ID | 关联需求 | verification_step | 自动化测试 | Test Type | 结果 |
|---------|----------|-------------------|-----------|-----------|------|
| ST-FUNC-010-001 | TS-FR-001, DM-FR-003 | verification_step[2] | N/A | Real | PENDING |
| ST-FUNC-010-002 | TS-FR-001, DM-FR-002 | verification_step[0] | N/A | Real | PENDING |
| ST-FUNC-010-003 | TS-FR-004 | verification_step[1] | N/A | Real | PENDING |
| ST-BNDRY-010-001 | TS-FR-001, DM-FR-003 | verification_step[0] | N/A | Real | PENDING |
| ST-BNDRY-010-002 | TS-FR-001 | verification_step[0,2] | N/A | Real | PENDING |
| ST-BNDRY-010-003 | TS-FR-004 | verification_step[1] | N/A | Real | PENDING |
| ST-SEC-010-001 | TS-FR-001, SEC-NFR-003 | verification_step[0,2] | N/A | Real | PENDING |

---

## Real Test Case Execution Summary

| Metric | Count |
|--------|-------|
| Total Real Test Cases | 7 |
| Passed | 0 |
| Failed | 0 |
| Pending | 7 |

> Real test cases = test cases with Test Type `Real` (executed against a real running environment, not Mock).
> Any Real test case FAIL blocks the feature from being marked `"passing"` — must be fixed and re-executed.
