# 测试用例集: Task Progress Tracking

**Feature ID**: 13
**关联需求**: TS-FR-003 (任务状态追踪), TS-FR-008 (任务历史与审计), AI-FR-003 (WebSocket实时通信), PERF-NFR-002 (响应时间)
**日期**: 2025-03-20
**测试标准**: ISO/IEC/IEEE 29119-3
**模板版本**: 1.0

---

## 摘要

| 类别 | 用例数 |
|------|--------|
| functional | 3 |
| boundary | 2 |
| ui | 0 |
| security | 0 |
| accessibility | 0 |
| performance | 1 |
| **合计** | **6** |

---

### 用例编号

ST-FUNC-013-001

### 关联需求

TS-FR-003 (任务状态追踪)

### 测试目标

验证任务进度正确计算：10个子任务中3个完成时，进度应显示为30%并列出已完成子任务

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少10个在线设备
- Agent池可以同时处理多个子任务

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建任务：`POST /api/v1/tasks`，name="Progress Tracking Task"，target_devices包含10个设备，operations为可控耗时的操作（如sleep 5-10秒） | 返回201，记录task_id |
| 2 | 查询任务初始状态：`GET /api/v1/tasks/{task_id}` | progress_percent = 0，所有子任务为"Pending" |
| 3 | 监控任务执行，等待恰好3个子任务完成 | 通过轮询`GET /api/v1/tasks/{task_id}/subtasks`统计 |
| 4 | 查询任务进度：`GET /api/v1/tasks/{task_id}` | progress_percent = 30（或30%的近似值，如30或29-31之间） |
| 5 | 检查completed_subtasks字段 | 包含已完成的3个子任务的ID列表 |
| 6 | 验证total_subtasks和completed_count | total_subtasks=10，completed_count=3 |

### 验证点

- 初始进度为0%
- 3个子任务完成后进度显示为30%
- completed_subtasks列表包含正确的子任务ID
- total_subtasks和completed_count字段准确
- 进度计算精度达到1%（满足SRS要求）

### 后置检查

- 等待任务完成，验证最终进度为100%
- 清理测试任务

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-FUNC-013-002

### 关联需求

TS-FR-003 (任务状态追踪), AI-FR-003 (WebSocket实时通信), PERF-NFR-002 (响应时间)

### 测试目标

验证通过WebSocket订阅进度事件时，状态变更应在1秒内推送更新

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少5个在线设备
- WebSocket服务可用：`wss://host/api/v1/ws`

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 建立WebSocket连接：`wss://host/api/v1/ws?token={auth_token}` | 连接成功，返回101 Switching Protocols |
| 2 | 订阅任务进度事件：发送`{"action": "subscribe", "topic": "task_progress"}` | 服务器确认订阅 |
| 3 | 创建任务：`POST /api/v1/tasks`，target_devices包含5个设备，operations为短耗时操作（如sleep 3秒） | 返回201，记录task_id |
| 4 | 记录任务创建时间T0 | 精确到毫秒 |
| 5 | 监听WebSocket消息 | 接收到`{"event": "task.created", "task_id": "..."}` |
| 6 | 记录第一个进度推送时间T1 | 当子任务状态变化时 |
| 7 | 计算推送延迟：T1 - T0 | 延迟应 < 1000ms（1秒） |
| 8 | 继续监听，验证每个子任务完成都有对应的事件推送 | 共收到5个子任务完成事件 |

### 验证点

- WebSocket连接成功建立
- 可以订阅任务进度主题
- 状态变更推送延迟 < 1秒
- 每个子任务完成都有对应的事件推送
- 事件消息格式正确，包含task_id、subtask_id、status、timestamp

### 后置检查

- 关闭WebSocket连接
- 清理测试任务

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-FUNC-013-003

### 关联需求

TS-FR-008 (任务历史与审计)

### 测试目标

验证已完成任务的历史查询应返回完整执行日志和时间戳

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少2个在线设备
- 至少有一个已完成的任务可供查询

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建并执行一个任务直到完成：`POST /api/v1/tasks` → 监控至完成 | 任务状态为"Completed"或"Failed" |
| 2 | 记录完成的task_id | - |
| 3 | 查询任务历史：`GET /api/v1/tasks/{task_id}/history` 或 `/logs` | 返回200，响应体包含完整执行日志 |
| 4 | 验证历史记录包含的字段 | 包含：task_id, name, created_at, started_at, completed_at, status, progress, subtasks[] |
| 5 | 验证子任务日志 | 每个子任务包含：subtask_id, device_id, status, started_at, completed_at, result, retry_count |
| 6 | 验证时间戳完整性 | 所有时间戳符合ISO 8601格式，started_at < completed_at |
| 7 | 查询任务审计日志：`GET /api/v1/audit-logs?resource_type=task&resource_id={task_id}` | 返回该任务相关的所有操作记录（创建、暂停、恢复等） |

### 验证点

- 历史记录包含任务完整生命周期信息
- 所有关键时间点都有记录（创建、开始、完成）
- 子任务执行详情完整
- 审计日志包含任务的所有操作记录
- 时间戳格式正确，逻辑上started_at < completed_at

### 后置检查

- 清理测试任务（如需要）

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-BNDRY-013-001

### 关联需求

TS-FR-003 (任务状态追踪)

### 测试目标

验证边界情况：任务部分失败时的进度计算

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少5个在线设备

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建任务：`POST /api/v1/tasks`，target_devices包含5个设备，其中2个设备的operations配置为必然失败（如无效命令） | 返回201，记录task_id |
| 2 | 监控任务执行直至完成 | 等待所有子任务结束 |
| 3 | 查询任务最终状态：`GET /api/v1/tasks/{task_id}` | 任务状态为"Failed"（部分失败）或"CompletedWithErrors" |
| 4 | 检查progress_percent | 应为100%（所有子任务都已结束，无论成功失败） |
| 5 | 检查子任务统计 | success_count + failed_count = 5，progress = 100% |
| 6 | 验证各子任务状态 | 3个Success，2个Failed |

### 验证点

- 任务在所有子任务结束后显示100%进度
- 成功和失败的子任务都有正确状态
- 响应中包含失败子任务的错误信息
- 进度计算包含所有子任务（成功+失败）

### 后置检查

- 清理测试任务

### 元数据

- **优先级**: Medium
- **类别**: boundary
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-BNDRY-013-002

### 关联需求

TS-FR-003 (任务状态追踪), TS-FR-008 (任务历史与审计)

### 测试目标

验证边界情况：大量子任务（如1000+）的进度跟踪性能和精度

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在或可以模拟大量设备（如100个实际设备）
- 系统可处理大规模任务

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建大规模任务：`POST /api/v1/tasks`，target_devices包含100个设备（或系统支持的最大数量） | 返回201，记录task_id |
| 2 | 监控任务进度API响应时间 | `GET /api/v1/tasks/{task_id}`响应时间 < 200ms |
| 3 | 在任务执行过程中多次查询进度（每10%查询一次） | 每次查询都能及时返回，无超时 |
| 4 | 验证进度精度 | 每个阶段的progress_percent与实际完成比例一致（误差<=1%） |
| 5 | 等待任务完成，查询历史记录 | 历史记录API响应时间 < 500ms |
| 6 | 验证历史记录完整性 | 包含所有100个子任务的执行记录 |

### 验证点

- 大规模任务进度查询性能满足要求（<200ms）
- 进度精度保持在1%以内
- 历史记录可以完整加载
- 系统在处理大量子任务时保持稳定

### 后置检查

- 清理测试任务

### 元数据

- **优先级**: Medium
- **类别**: boundary
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-PERF-013-001

### 关联需求

TS-FR-003 (任务状态追踪), AI-FR-003 (WebSocket实时通信), PERF-NFR-002 (响应时间)

### 测试目标

验证实时进度更新的延迟满足性能要求（<2秒）

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少20个在线设备
- WebSocket服务可用
- 系统负载正常

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 建立WebSocket连接并订阅进度事件 | 连接和订阅成功 |
| 2 | 创建任务：`POST /api/v1/tasks`，target_devices包含20个设备，operations为sleep 2秒的操作 | 返回201，记录task_id |
| 3 | 对每个子任务完成事件，记录：子任务实际完成时间T_complete（通过API轮询确认），收到WebSocket推送时间T_push | 多次采样 |
| 4 | 计算推送延迟：T_push - T_complete | 对20个子任务分别计算 |
| 5 | 统计平均延迟和最大延迟 | 平均延迟 < 1000ms，最大延迟 < 2000ms |
| 6 | 关闭WebSocket，改用SSE（Server-Sent Events）测试（如果支持） | 验证另一种实时推送方式的延迟 |

### 验证点

- WebSocket推送平均延迟 < 1秒
- WebSocket推送最大延迟 < 2秒
- 所有子任务完成都有对应的推送事件
- 推送消息格式正确，包含完整的进度信息

### 后置检查

- 关闭WebSocket连接
- 清理测试任务

### 元数据

- **优先级**: High
- **类别**: performance
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

## 可追溯矩阵

| 用例 ID | 关联需求 | verification_step | 自动化测试 | Test Type | 结果 |
|---------|----------|-------------------|-----------|-----------|------|
| ST-FUNC-013-001 | TS-FR-003 | verification_step[0] | N/A | Real | PENDING |
| ST-FUNC-013-002 | TS-FR-003, AI-FR-003 | verification_step[1] | N/A | Real | PENDING |
| ST-FUNC-013-003 | TS-FR-008 | verification_step[2] | N/A | Real | PENDING |
| ST-BNDRY-013-001 | TS-FR-003 | verification_step[0] | N/A | Real | PENDING |
| ST-BNDRY-013-002 | TS-FR-003, TS-FR-008 | verification_step[0,2] | N/A | Real | PENDING |
| ST-PERF-013-001 | TS-FR-003, AI-FR-003, PERF-NFR-002 | verification_step[1] | N/A | Real | PENDING |

---

## Real Test Case Execution Summary

| Metric | Count |
|--------|-------|
| Total Real Test Cases | 6 |
| Passed | 0 |
| Failed | 0 |
| Pending | 6 |

> Real test cases = test cases with Test Type `Real` (executed against a real running environment, not Mock).
> Any Real test case FAIL blocks the feature from being marked `"passing"` — must be fixed and re-executed.
