# 测试用例集: Task Scheduler Engine

**Feature ID**: 11
**关联需求**: TS-FR-002 (并行任务执行), TS-FR-004 (任务依赖管理), TS-FR-007 (任务调度策略), TS-FR-006 (任务取消与回滚)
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
| **合计** | **7** |

---

### 用例编号

ST-FUNC-011-001

### 关联需求

TS-FR-007 (任务调度策略)

### 测试目标

验证高优先级任务应优先于中、低优先级任务被调度执行

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少3个在线设备
- Agent池处于空闲状态（无正在执行的任务）
- 所有测试设备可被同时操作

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建低优先级任务：`POST /api/v1/tasks`，priority="Low"，name="Low Priority Task" | 返回201，记录task_id_low |
| 2 | 创建中优先级任务：`POST /api/v1/tasks`，priority="Medium"，name="Medium Priority Task" | 返回201，记录task_id_medium |
| 3 | 创建高优先级任务：`POST /api/v1/tasks`，priority="High"，name="High Priority Task" | 返回201，记录task_id_high |
| 4 | 等待3秒让调度器处理 | 调度器完成优先级排序 |
| 5 | 查询所有任务状态：`GET /api/v1/tasks` | 高优先级任务状态应为"Running"或已完成，低优先级任务状态应为"Pending" |
| 6 | 通过WebSocket或轮询监控任务启动时间 | 高优先级任务的started_at时间早于中、低优先级任务 |

### 验证点

- 高优先级任务优先进入"Running"状态
- 任务启动顺序为：High → Medium → Low
- 每个任务的started_at时间戳符合优先级顺序
- 低优先级任务在高优先级任务完成前保持"Pending"状态

### 后置检查

- 等待所有任务完成
- 验证执行顺序符合优先级规则

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-FUNC-011-002

### 关联需求

TS-FR-004 (任务依赖管理)

### 测试目标

验证任务B依赖任务A时，当任务A完成后任务B应自动开始执行

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少2个在线设备
- Agent池处于空闲状态

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建任务A：`POST /api/v1/tasks`，name="Task A"，operations为耗时较短的操作（如status检查） | 返回201，记录task_id_a |
| 2 | 创建任务B：`POST /api/v1/tasks`，name="Task B"，dependencies=[task_id_a]，operations为目标设备上的操作 | 返回201，记录task_id_b |
| 3 | 查询任务B状态：`GET /api/v1/tasks/{task_id_b}` | 状态为"Pending"（等待依赖完成） |
| 4 | 监控任务A执行，直到完成 | 任务A状态变为"Completed" |
| 5 | 等待1-2秒后查询任务B状态 | 任务B状态自动变为"Running" |
| 6 | 检查任务B的started_at字段 | started_at时间晚于任务A的completed_at时间 |

### 验证点

- 任务B初始状态为"Pending"（等待依赖）
- 任务A完成后，任务B自动开始执行
- 任务B的started_at > 任务A的completed_at
- 任务B成功执行完成

### 后置检查

- 验证两个任务都已完成

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-FUNC-011-003

### 关联需求

TS-FR-006 (任务取消与回滚)

### 测试目标

验证运行中的任务在收到暂停请求后，应在当前子任务完成后暂停

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少5个在线设备
- Agent池可以并行处理多个子任务

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建长时间运行任务：`POST /api/v1/tasks`，name="Pausable Task"，target_devices包含5个设备，operations为耗时操作（如sleep 30秒） | 返回201，记录task_id |
| 2 | 等待任务进入"Running"状态 | 查询任务状态确认 |
| 3 | 等待部分子任务完成（约2-3个子任务完成） | 查询子任务列表确认 |
| 4 | 发送暂停请求：`POST /api/v1/tasks/{task_id}/pause` | 返回200状态码，确认暂停请求已接收 |
| 5 | 持续监控任务状态（每2秒查询一次） | 已运行的子任务继续执行完成，未开始的子任务保持等待 |
| 6 | 等待约10秒后查询任务状态 | 任务状态变为"Paused" |
| 7 | 检查子任务状态分布 | 部分子任务为"Success"，部分为"Pending"（未开始），没有"Running"状态的子任务 |

### 验证点

- 暂停请求返回200成功
- 正在执行的子任务继续完成（优雅暂停）
- 未开始的子任务保持"Pending"状态
- 任务最终状态为"Paused"
- 已完成的子任务数量 >= 1

### 后置检查

- 发送恢复请求或取消任务

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-BNDRY-011-001

### 关联需求

TS-FR-004 (任务依赖管理)

### 测试目标

验证边界情况：依赖任务失败时，依赖它的任务应如何处理（失败传播或继续）

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少2个在线设备
- 可以创建必然失败的任务（如无效命令）

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建任务A（会失败）：`POST /api/v1/tasks`，name="Failing Task A"，operations为无效命令（如`invalid_command_xyz`） | 返回201，记录task_id_a |
| 2 | 创建任务B（依赖A）：`POST /api/v1/tasks`，name="Task B Depends on A"，dependencies=[task_id_a]，operations为有效命令 | 返回201，记录task_id_b |
| 3 | 监控任务A执行直至失败 | 任务A状态变为"Failed" |
| 4 | 查询任务B状态 | 根据系统设计，任务B状态应为"Failed"（依赖失败）或保持"Pending"（等待依赖成功） |
| 5 | 验证系统行为符合预期 | 如果任务B变为"Failed"，验证错误消息提及依赖任务失败；如果保持"Pending"，验证系统不会调度执行 |

### 验证点

- 任务A最终状态为"Failed"
- 任务B不会在上游任务失败前开始执行
- 系统正确处理失败依赖（根据设计：传播失败或保持等待）
- 错误消息清晰说明失败原因

### 后置检查

- 清理测试任务

### 元数据

- **优先级**: High
- **类别**: boundary
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-BNDRY-011-002

### 关联需求

TS-FR-007 (任务调度策略), TS-FR-002 (并行任务执行)

### 测试目标

验证边界情况：大量任务同时提交时的队列行为和公平性

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少1个在线设备
- Agent池大小有限（如默认10个）

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 快速连续创建20个高优先级任务（循环发送请求） | 所有请求返回201，记录所有task_id |
| 2 | 立即查询任务队列：`GET /api/v1/tasks?status=Pending` | 返回多个Pending状态的任务 |
| 3 | 查询运行中任务：`GET /api/v1/tasks?status=Running` | 运行中任务数量不超过Agent池大小（如<=10） |
| 4 | 等待所有任务完成 | 所有任务最终完成（成功或失败） |
| 5 | 统计各任务的开始时间 | 任务按提交顺序和优先级混合调度，无任务被饿死 |

### 验证点

- 所有20个任务都被接受（返回201）
- 并发执行的任务数不超过Agent池容量
- 多余任务在队列中等待（Pending状态）
- 所有任务最终都被调度执行
- 没有任务被无限期饿死

### 后置检查

- 清理所有测试任务

### 元数据

- **优先级**: Medium
- **类别**: boundary
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-PERF-011-001

### 关联需求

TS-FR-002 (并行任务执行), PERF-NFR-002 (响应时间)

### 测试目标

验证任务调度延迟满足性能要求（任务分发延迟 < 1秒）

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少10个在线设备
- 系统负载正常（无其他高负载任务）

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 记录当前时间T0 | 精确到毫秒 |
| 2 | 创建任务：`POST /api/v1/tasks`，target_devices包含10个设备，operations为简单命令 | 返回201，记录task_id |
| 3 | 以100ms间隔轮询任务状态，直到状态变为"Running" | 记录首次检测到"Running"状态的时间T1 |
| 4 | 计算调度延迟：T1 - T0 | 延迟应 < 1000ms（1秒） |
| 5 | 检查所有子任务状态 | 所有子任务应在短时间内（<2秒）全部进入"Running"状态 |
| 6 | 重复步骤1-5共5次，取平均调度延迟 | 平均延迟 < 1000ms |

### 验证点

- 单个任务的调度延迟 < 1000ms
- 所有子任务的启动延迟 < 2000ms
- 多次测试的平均延迟 < 1000ms
- 在100并发场景下延迟增加不超过50%

### 后置检查

- 等待任务完成并清理

### 元数据

- **优先级**: Medium
- **类别**: performance
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

## 可追溯矩阵

| 用例 ID | 关联需求 | verification_step | 自动化测试 | Test Type | 结果 |
|---------|----------|-------------------|-----------|-----------|------|
| ST-FUNC-011-001 | TS-FR-007 | verification_step[0] | N/A | Real | PENDING |
| ST-FUNC-011-002 | TS-FR-004 | verification_step[1] | N/A | Real | PENDING |
| ST-FUNC-011-003 | TS-FR-006 | verification_step[2] | N/A | Real | PENDING |
| ST-BNDRY-011-001 | TS-FR-004 | verification_step[1] | N/A | Real | PENDING |
| ST-BNDRY-011-002 | TS-FR-007, TS-FR-002 | verification_step[0] | N/A | Real | PENDING |
| ST-PERF-011-001 | TS-FR-002, PERF-NFR-002 | verification_step[0,1] | N/A | Real | PENDING |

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
