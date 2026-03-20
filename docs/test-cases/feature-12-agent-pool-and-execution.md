# 测试用例集: Agent Pool and Execution

**Feature ID**: 12
**关联需求**: AS-FR-001 (Agent生命周期管理), AS-FR-002 (并行执行引擎), TS-FR-005 (任务超时与重试), AS-FR-004 (负载均衡)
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
| security | 0 |
| accessibility | 0 |
| performance | 1 |
| **合计** | **7** |

---

### 用例编号

ST-FUNC-012-001

### 关联需求

AS-FR-001 (Agent生命周期管理), AS-FR-002 (并行执行引擎)

### 测试目标

验证Agent池的并发控制：当提交超过池大小的子任务时，只有池大小的任务并发执行，其余排队等待

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- Agent池大小配置为100（或系统默认值）
- 数据库中存在至少150个在线设备（或模拟150个目标）
- 系统资源充足支持100并发

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 检查当前Agent池配置：`GET /api/v1/system/config` | 确认max_agents = 100 |
| 2 | 创建任务：`POST /api/v1/tasks`，target_devices包含150个不同设备，operations为耗时30秒的操作 | 返回201，记录task_id |
| 3 | 任务提交后等待2秒 | 系统开始调度子任务 |
| 4 | 查询任务子任务状态：`GET /api/v1/tasks/{task_id}/subtasks` | 统计各状态子任务数量 |
| 5 | 验证运行中子任务数量 | Running状态的子任务数 <= 100（Agent池大小） |
| 6 | 验证等待中子任务数量 | Pending状态的子任务数 >= 50（150-100） |
| 7 | 持续监控（每5秒查询一次），直到任务完成 | 随着子任务完成，新的子任务从Pending变为Running，但总数保持<=100 |

### 验证点

- 任意时刻Running状态的子任务数不超过Agent池大小（100）
- 初始时有50个子任务处于Pending状态
- 随着执行进行，Pending子任务逐渐变为Running
- 所有150个子任务最终都完成执行

### 后置检查

- 验证所有子任务完成
- 统计总执行时间，确认并发执行提高效率

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-FUNC-012-002

### 关联需求

AS-FR-002 (并行执行引擎)

### 测试目标

验证Agent执行子任务后，能够正确捕获和返回执行结果（成功/失败状态）

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少2个在线设备

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建设备A的成功任务：`POST /api/v1/tasks`，target_devices=[device-a]，operations为有效命令（如`echo success`） | 返回201，记录task_id_success |
| 2 | 创建设备B的失败任务：`POST /api/v1/tasks`，target_devices=[device-b]，operations为无效命令（如`exit 1`） | 返回201，记录task_id_fail |
| 3 | 等待两个任务完成 | 通过轮询查询任务状态 |
| 4 | 查询成功任务的子任务详情：`GET /api/v1/tasks/{task_id_success}/subtasks` | 子任务状态为"Success" |
| 5 | 检查成功子任务的result字段 | result包含stdout="success"，exit_code=0，error=null |
| 6 | 查询失败任务的子任务详情：`GET /api/v1/tasks/{task_id_fail}/subtasks` | 子任务状态为"Failed" |
| 7 | 检查失败子任务的result字段 | result包含exit_code!=0，error字段包含错误信息 |

### 验证点

- 成功子任务状态为"Success"
- 成功子任务result包含stdout、stderr、exit_code
- 失败子任务状态为"Failed"
- 失败子任务result包含错误详情和exit_code
- 结果中包含执行时间戳（started_at, completed_at）

### 后置检查

- 清理测试任务

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-FUNC-012-003

### 关联需求

TS-FR-005 (任务超时与重试), AS-FR-001 (Agent生命周期管理)

### 测试目标

验证失败的子任务在重试策略允许时，能够被重新排队并以指数退避方式重试

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少1个在线设备
- 已配置重试策略：max_retries=3，backoff_strategy=exponential

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建任务：`POST /api/v1/tasks`，设置retry_policy：`{"max_retries": 3, "backoff_strategy": "exponential", "initial_delay": 1}`，operations为前两次失败、第三次成功的命令（或使用mock） | 返回201，记录task_id |
| 2 | 监控子任务执行，记录每次重试的时间 | 通过API查询子任务状态变化 |
| 3 | 验证第一次重试延迟 | 第一次失败后约1秒开始重试 |
| 4 | 验证第二次重试延迟 | 第二次失败后约2秒开始重试 |
| 5 | 验证第三次重试延迟 | 第三次失败后约4秒开始重试 |
| 6 | 查询最终子任务状态 | 最终状态为"Success"（如果模拟第三次成功）或"Failed" |
| 7 | 检查子任务的retry_count字段 | retry_count = 实际重试次数（1-3之间） |

### 验证点

- 子任务失败后被重新调度
- 重试间隔呈指数增长（1s, 2s, 4s...）
- retry_count字段正确记录重试次数
- 每次重试都有独立的执行记录
- 重试次数不超过max_retries配置

### 后置检查

- 清理测试任务

### 元数据

- **优先级**: High
- **类别**: functional
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-BNDRY-012-001

### 关联需求

AS-FR-001 (Agent生命周期管理)

### 测试目标

验证边界情况：Agent池耗尽时的行为和 graceful 处理

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- Agent池大小配置为较小的值（如5）便于测试
- 数据库中存在至少10个在线设备

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 修改配置使Agent池大小为5（如通过API或配置文件） | 配置生效 |
| 2 | 创建长耗时任务：`POST /api/v1/tasks`，target_devices包含10个设备，operations为60秒的操作 | 返回201，记录task_id_1 |
| 3 | 立即创建第二个任务：`POST /api/v1/tasks`，target_devices包含3个设备 | 返回201，记录task_id_2 |
| 4 | 查询第二个任务状态 | 由于Agent池被第一个任务占满，第二个任务的子任务保持"Pending" |
| 5 | 等待第一个任务部分完成（约30秒） | 部分Agent被释放 |
| 6 | 再次查询第二个任务状态 | 第二个任务的子任务开始变为"Running" |

### 验证点

- Agent池满时新任务的子任务保持Pending
- 系统不崩溃，不返回错误
- Agent释放后自动调度等待的子任务
- 任务按优先级和提交时间公平调度

### 后置检查

- 恢复Agent池默认配置
- 等待并清理所有任务

### 元数据

- **优先级**: Medium
- **类别**: boundary
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-BNDRY-012-002

### 关联需求

TS-FR-005 (任务超时与重试), AS-FR-001 (Agent生命周期管理)

### 测试目标

验证边界情况：重试次数耗尽后任务应标记为最终失败

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少1个在线设备

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建任务：`POST /api/v1/tasks`，设置retry_policy：`{"max_retries": 2}`，operations为必然失败的命令（如`exit 1`） | 返回201，记录task_id |
| 2 | 监控任务执行直至最终状态 | 通过API轮询查询 |
| 3 | 等待足够时间让所有重试完成 | 考虑重试间隔时间 |
| 4 | 查询子任务最终状态 | 状态为"Failed"（非"Retrying"） |
| 5 | 检查子任务的retry_count | retry_count = 2（达到max_retries） |
| 6 | 检查子任务不再有新的执行记录 | 重试停止，不再产生新的执行日志 |

### 验证点

- 子任务最终状态为"Failed"
- retry_count等于max_retries配置
- 重试达到上限后停止重试
- 子任务状态不再变化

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

ST-BNDRY-012-003

### 关联需求

AS-FR-002 (并行执行引擎), AS-FR-004 (负载均衡)

### 测试目标

验证边界情况：任务超时后Agent应终止执行并释放资源

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- 数据库中存在至少1个在线设备

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 创建超时任务：`POST /api/v1/tasks`，设置timeout=10秒，operations为长时间运行的命令（如`sleep 60`） | 返回201，记录task_id |
| 2 | 监控任务状态 | 任务进入"Running"状态 |
| 3 | 等待10秒（超时时间） | 超时触发 |
| 4 | 查询子任务状态 | 子任务状态变为"Failed"或"Timeout" |
| 5 | 检查Agent是否被释放 | 查询系统Agent池状态，该Agent回到可用状态 |
| 6 | 检查子任务result字段 | result包含timeout错误信息，execution_time约等于timeout值 |

### 验证点

- 子任务在超时后终止
- 子任务状态正确标记为失败
- Agent资源被释放回池中
- 结果中包含超时相关的错误信息
- 子任务实际执行时间 <= timeout + 容错时间（如2秒）

### 后置检查

- 清理测试任务
- 确认Agent池恢复正常

### 元数据

- **优先级**: High
- **类别**: boundary
- **已自动化**: No
- **测试引用**: N/A
- **Test Type**: Real

---

### 用例编号

ST-PERF-012-001

### 关联需求

AS-FR-002 (并行执行引擎), PERF-NFR-001 (并发处理能力)

### 测试目标

验证Agent池性能满足100并发要求，CPU利用率>80%

### 前置条件

- 系统服务已启动并正常运行
- 已通过API认证获取有效Token
- Agent池配置为100
- 数据库中存在至少100个在线设备
- 系统监控指标可查询（如Prometheus /metrics端点）

### 测试步骤

| Step | 操作 | 预期结果 |
| ---- | ---- | -------- |
| 1 | 查询系统当前负载：`GET /metrics` 或系统API | 记录初始CPU和内存使用 |
| 2 | 创建并发任务：`POST /api/v1/tasks`，target_devices包含100个设备，operations为CPU密集型操作（如计算任务） | 返回201，记录task_id |
| 3 | 等待所有子任务进入Running状态（约5秒） | 通过API确认 |
| 4 | 查询系统CPU利用率：`GET /metrics` | CPU利用率 > 80% |
| 5 | 统计任务吞吐量 | 记录每秒完成的子任务数 |
| 6 | 等待任务完成，计算总耗时 | 100个并发任务完成时间符合预期 |

### 验证点

- 系统支持100个并行Agent
- 并发执行时CPU利用率 > 80%
- 无Agent创建或执行错误
- 任务吞吐量满足性能要求
- 系统在并发期间保持响应（API延迟<200ms）

### 后置检查

- 等待任务完成
- 确认系统资源释放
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
| ST-FUNC-012-001 | AS-FR-001, AS-FR-002 | verification_step[0] | N/A | Real | PENDING |
| ST-FUNC-012-002 | AS-FR-002 | verification_step[1] | N/A | Real | PENDING |
| ST-FUNC-012-003 | TS-FR-005, AS-FR-001 | verification_step[2] | N/A | Real | PENDING |
| ST-BNDRY-012-001 | AS-FR-001 | verification_step[0] | N/A | Real | PENDING |
| ST-BNDRY-012-002 | TS-FR-005, AS-FR-001 | verification_step[2] | N/A | Real | PENDING |
| ST-BNDRY-012-003 | AS-FR-002, AS-FR-004 | verification_step[0,1] | N/A | Real | PENDING |
| ST-PERF-012-001 | AS-FR-002, PERF-NFR-001 | verification_step[0,1] | N/A | Real | PENDING |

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
