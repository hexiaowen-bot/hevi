# Feature #19: WebSocket Real-time API - System Test Cases

**Feature ID**: 19  
**Feature Title**: WebSocket Real-time API  
**Category**: api  
**Priority**: high  
**Date**: 2025-03-20  
**Standard**: ISO/IEC/IEEE 29119-3  
**Related Requirements**: AI-FR-003, DM-FR-003, PERF-NFR-003, REL-NFR-001, SEC-NFR-001, IFR-COM-003  

---

## Test Case Summary

| Category | Count | Description |
|----------|-------|-------------|
| FUNC (Functional) | 3 | Happy path and error path testing |
| BNDRY (Boundary) | 2 | Connection limits, timeout, reconnect |
| SEC (Security) | 2 | Auth, DoS prevention, message validation |
| **Total** | **7** | |

---

## Test Cases

### ST-FUNC-019-001: WebSocket Device Status Subscription

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证WebSocket连接后订阅设备事件，能够实时接收DeviceStatusChanged事件。

**Preconditions**:
1. hevi服务器已启动并运行
2. WebSocket服务已启用（端口8080）
3. 至少有一个设备已注册且可变更状态
4. 用户已认证并持有有效的JWT令牌

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 建立WebSocket连接: `wscat -c "ws://localhost:8080/ws?token=$TOKEN"` | 连接成功建立，返回101 Switching Protocols |
| 2 | 验证连接响应 | 收到 `{"type": "connected", "connection_id": "..."}` 消息 |
| 3 | 发送订阅设备事件消息: `{"action": "subscribe", "event_types": ["DeviceStatusChanged"]}` | 消息发送成功 |
| 4 | 验证订阅确认 | 收到 `{"type": "subscribed", "event_types": ["DeviceStatusChanged"]}` |
| 5 | 触发设备状态变更（通过REST API断开设备连接） | 设备状态变更触发 |
| 6 | 等待WebSocket消息 | 收到 `DeviceStatusChanged` 事件消息 |
| 7 | 验证事件消息结构 | 包含 `device_id`, `old_status`, `new_status`, `timestamp` |
| 8 | 触发另一个设备状态变更 | 设备状态再次变更 |
| 9 | 验证再次收到事件 | 实时收到第二个状态变更事件 |
| 10 | 发送取消订阅消息: `{"action": "unsubscribe", "event_types": ["DeviceStatusChanged"]}` | 取消订阅成功 |
| 11 | 再次触发状态变更 | 不再收到状态变更事件 |
| 12 | 关闭WebSocket连接 | 连接正常关闭 |

**Postconditions**:
- WebSocket连接已关闭
- 订阅状态已清理
- 无资源泄漏

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: AI-FR-003, DM-FR-003  

---

### ST-FUNC-019-002: WebSocket Broadcast Performance Under Load

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证在1000个并发WebSocket连接下，广播事件能在100ms内送达所有客户端。

**Preconditions**:
1. hevi服务器已启动并运行
2. 服务器配置支持1000+并发连接
3. 负载测试工具已准备（如k6, websocat批量模式）
4. 系统资源监控已就绪

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 启动1000个WebSocket客户端连接到 `/ws` | 所有连接成功建立 |
| 2 | 让每个客户端订阅设备状态变更事件 | 所有订阅成功 |
| 3 | 记录连接建立时间 | 所有连接在5秒内建立完成 |
| 4 | 准备一个测试设备用于触发状态变更 | 设备ID记录完成 |
| 5 | 启动计时器并通过REST API触发设备状态变更 | 状态变更请求发送 |
| 6 | 所有1000个客户端记录收到消息的时间戳 | 时间戳记录完成 |
| 7 | 计算每个客户端的接收延迟 | 延迟 = 接收时间 - 触发时间 |
| 8 | 验证最大延迟 < 100ms | 所有客户端接收延迟 < 100ms |
| 9 | 验证P95延迟 < 50ms | 95%的客户端延迟 < 50ms |
| 10 | 验证消息顺序一致性 | 所有客户端按相同顺序接收事件 |
| 11 | 检查服务器资源使用 | CPU和内存使用在合理范围内 |
| 12 | 断开所有客户端连接 | 连接正常关闭 |

**Postconditions**:
- 所有WebSocket连接已关闭
- 服务器资源已释放
- 性能指标已记录

**Verification Step Mapping**: verification_step_2  
**SRS Trace**: AI-FR-003, PERF-NFR-003, PERF-NFR-002  

---

### ST-FUNC-019-003: Message Queue and Reconnect Delivery

**Category**: FUNC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证断线客户端重连后能够接收到断线期间发送的消息（最多5分钟内的消息）。

**Preconditions**:
1. hevi服务器已启动并运行
2. WebSocket服务支持消息队列和断线重连
3. 用户已认证
4. 有一个测试设备

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 建立WebSocket连接并记录client_id | 连接成功，client_id: `client-001` |
| 2 | 订阅设备状态变更事件 | 订阅成功 |
| 3 | 断开网络连接（模拟断线） | 连接断开，服务器检测到断线 |
| 4 | 等待3秒后通过REST API触发设备状态变更 | 状态变更触发 |
| 5 | 再次触发另一个状态变更 | 第二个状态变更触发 |
| 6 | 等待总共10秒后恢复网络连接 | 网络恢复 |
| 7 | 使用相同client_id重新连接WebSocket | 重连成功 |
| 8 | 发送恢复会话请求: `{"action": "resume", "client_id": "client-001", "last_sequence": 0}` | 恢复请求发送 |
| 9 | 等待服务器发送队列中的消息 | 收到断线期间的两个状态变更事件 |
| 10 | 验证消息包含断线期间的事件 | 事件顺序正确，无遗漏 |
| 11 | 验证消息包含时间戳 | 包含原始发送时间戳 |
| 12 | 触发新的状态变更，验证实时接收 | 实时收到新事件 |
| 13 | 测试超过5分钟的场景：断线6分钟后重连 | 只能收到最近5分钟的消息 |

**Postconditions**:
- 会话状态正确恢复
- 消息队列已消费
- 连接保持活跃

**Verification Step Mapping**: verification_step_3  
**SRS Trace**: AI-FR-003, REL-NFR-001  

---

### ST-BNDRY-019-001: WebSocket Connection Limits

**Category**: BNDRY  
**Test Type**: Real  
**Priority**: medium  

**Description**:  
验证WebSocket连接数限制和连接行为边界。

**Preconditions**:
1. hevi服务器已启动并运行
2. 知道服务器的WebSocket连接数限制（如每IP 100，总计10000）
3. 负载生成工具已准备

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 从同一IP创建101个WebSocket连接 | 前N个连接成功（如100个） |
| 2 | 检查第101个连接的响应 | 返回429或连接被拒绝 |
| 3 | 关闭其中一个已建立的连接 | 连接正常关闭 |
| 4 | 立即尝试创建新连接 | 新连接成功（释放了一个槽位） |
| 5 | 创建连接后不发送任何消息 | 连接保持活跃 |
| 6 | 等待空闲超时时间（如60秒） | 等待完成 |
| 7 | 检查连接状态 | 服务器因空闲超时而关闭连接 |
| 8 | 尝试发送超大消息（如10MB） | 消息发送尝试 |
| 9 | 检查服务器响应 | 连接被关闭或消息被拒绝 |
| 10 | 验证速率限制：快速发送100条消息 | 消息被限流或连接被关闭 |

**Postconditions**:
- 所有测试连接已关闭
- 连接槽位已释放
- 服务器保持稳定

**Verification Step Mapping**: verification_step_2  
**SRS Trace**: PERF-NFR-003, SEC-NFR-002  

---

### ST-BNDRY-019-002: WebSocket Protocol Edge Cases

**Category**: BNDRY  
**Test Type**: Real  
**Priority**: medium  

**Description**:  
验证WebSocket协议边界情况的处理，包括ping/pong、关闭码等。

**Preconditions**:
1. hevi服务器已启动并运行
2. WebSocket客户端支持高级协议控制

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 建立WebSocket连接后不发送任何消息 | 连接保持，服务器发送ping帧 |
| 2 | 不响应服务器的ping帧 | 服务器在超时后关闭连接 |
| 3 | 建立新连接，正确响应ping帧 | 连接保持活跃 |
| 4 | 发送二进制帧而非文本帧 | 服务器拒绝或正确处理 |
| 5 | 发送分片消息 | 服务器正确重组分片 |
| 6 | 发送关闭帧，code=1000（正常关闭） | 服务器正常关闭连接 |
| 7 | 发送关闭帧，code=1001（离开） | 服务器正常关闭连接 |
| 8 | 发送关闭帧，code=1002（协议错误） | 服务器关闭连接 |
| 9 | 发送无效UTF-8文本 | 服务器返回1007（无效数据）关闭码 |
| 10 | 发送超过最大帧大小的消息 | 服务器返回1009（消息过大）关闭码 |
| 11 | 建立连接后立即发送大量消息（1000条/秒） | 服务器限流或关闭连接 |

**Postconditions**:
- 所有连接已关闭
- 服务器资源已释放
- 无协议错误残留

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: IFR-COM-003, SEC-NFR-003  

---

### ST-SEC-019-001: WebSocket Authentication and Token Validation

**Category**: SEC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证WebSocket连接的认证机制和令牌验证。

**Preconditions**:
1. hevi服务器已启动并运行
2. 有有效和无效的JWT令牌

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 不带token参数连接: `wscat -c "ws://localhost:8080/ws"` | 连接被拒绝，返回401或立即关闭 |
| 2 | 使用无效token连接: `wscat -c "ws://localhost:8080/ws?token=invalid_token"` | 连接被拒绝 |
| 3 | 使用过期token连接 | 连接被拒绝 |
| 4 | 使用有效token连接 | 连接成功建立 |
| 5 | 连接建立后，在服务器端使token失效（如用户登出） | token失效处理 |
| 6 | 客户端发送消息 | 服务器关闭连接或拒绝消息 |
| 7 | 尝试使用URL参数传递过长的token（>8KB） | 连接被拒绝或414错误 |
| 8 | 使用子协议协商: `wscat -c "ws://localhost:8080/ws?token=$TOKEN" --subprotocol "hevi-v1"` | 子协议协商成功 |
| 9 | 使用错误的子协议 | 服务器拒绝或忽略 |
| 10 | 验证Origin头检查: 从非法origin连接 | 连接被拒绝 |

**Postconditions**:
- 未授权连接已关闭
- 授权连接保持安全
- 令牌验证机制正常工作

**Verification Step Mapping**: verification_step_1  
**SRS Trace**: SEC-NFR-002, AI-FR-005  

---

### ST-SEC-019-002: WebSocket Message Security Validation

**Category**: SEC  
**Test Type**: Real  
**Priority**: high  

**Description**:  
验证WebSocket消息的安全验证，防止注入和恶意消息。

**Preconditions**:
1. hevi服务器已启动并运行
2. 已建立认证的WebSocket连接

**Test Steps**:

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | 发送非JSON格式的消息: `not json` | 服务器返回错误消息，连接保持 |
| 2 | 发送超大JSON消息（>1MB） | 服务器关闭连接（1009） |
| 3 | 发送深度嵌套JSON（>100层） | 服务器拒绝或返回错误 |
| 4 | 发送包含HTML/Script的消息: `{"action": "<script>alert('xss')</script>"}` | 内容被转义或拒绝 |
| 5 | 发送SQL注入模式: `{"action": "subscribe", "event_types": ["' OR '1'='1"]}` | 事件类型验证失败 |
| 6 | 发送原型污染消息: `{"action": "test", "__proto__": {"isAdmin": true}}` | 原型未被污染 |
| 7 | 发送未授权的订阅请求（订阅未授权的事件类型） | 订阅被拒绝 |
| 8 | 快速发送大量消息（DoS测试，10000条/秒） | 服务器限流或关闭连接 |
| 9 | 发送格式正确但无效的消息: `{"action": "invalid_action"}` | 返回错误，不崩溃 |
| 10 | 验证消息不会跨会话泄露（确认自己的消息不会发送到其他连接） | 消息隔离正确 |

**Postconditions**:
- 测试连接已关闭
- 系统安全未受威胁
- 无消息泄露

**Verification Step Mapping**: verification_step_1, verification_step_3  
**SRS Trace**: SEC-NFR-003, SEC-NFR-002  

---

## Traceability Matrix

| Case ID | Requirement | Verification Step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-019-001 | AI-FR-003, DM-FR-003 | verification_step_1 | PENDING |
| ST-FUNC-019-002 | AI-FR-003, PERF-NFR-003, PERF-NFR-002 | verification_step_2 | PENDING |
| ST-FUNC-019-003 | AI-FR-003, REL-NFR-001 | verification_step_3 | PENDING |
| ST-BNDRY-019-001 | PERF-NFR-003, SEC-NFR-002 | verification_step_2 | PENDING |
| ST-BNDRY-019-002 | IFR-COM-003, SEC-NFR-003 | verification_step_1 | PENDING |
| ST-SEC-019-001 | SEC-NFR-002, AI-FR-005 | verification_step_1 | PENDING |
| ST-SEC-019-002 | SEC-NFR-003, SEC-NFR-002 | verification_step_1,3 | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Category | Execution Date | Executor | Status | Notes |
|---------|----------|----------------|----------|--------|-------|
| ST-FUNC-019-001 | FUNC | - | - | NOT_EXECUTED | - |
| ST-FUNC-019-002 | FUNC | - | - | NOT_EXECUTED | - |
| ST-FUNC-019-003 | FUNC | - | - | NOT_EXECUTED | - |
| ST-BNDRY-019-001 | BNDRY | - | - | NOT_EXECUTED | - |
| ST-BNDRY-019-002 | BNDRY | - | - | NOT_EXECUTED | - |
| ST-SEC-019-001 | SEC | - | - | NOT_EXECUTED | - |
| ST-SEC-019-002 | SEC | - | - | NOT_EXECUTED | - |

---

## Notes

### Environment Setup
- WebSocket URL: `ws://localhost:8080/ws` (HTTP) / `wss://localhost:8443/ws` (HTTPS)
- Authentication: Token via query parameter `?token=JWT_TOKEN`
- Subprotocol: `hevi-v1` (可选)

### Test Dependencies
- Feature #16 (REST API Foundation) - 用于触发事件
- Feature #3 (Device Status Monitoring) - 用于生成状态变更事件

### Prerequisites
- 安装WebSocket客户端工具（如wscat）: `npm install -g wscat`
- 准备负载测试工具（如k6）用于并发连接测试
- 配置服务器支持所需的WebSocket功能

### Sample Commands
```bash
# 使用wscat连接WebSocket
wscat -c "ws://localhost:8080/ws?token=$TOKEN"

# 订阅设备事件
{"action": "subscribe", "event_types": ["DeviceStatusChanged"]}

# 使用curl触发设备状态变更（在另一个终端）
curl -X POST http://localhost:8080/api/v1/devices/$DEVICE_ID/disconnect \
  -H "Authorization: Bearer $TOKEN"

# 压力测试1000并发连接
# 使用k6脚本或websocat批量模式
```

### Performance Test Notes
- 对于ST-FUNC-019-002，需要分布式测试工具生成1000并发连接
- 建议在不同机器上运行客户端以避免客户端瓶颈
- 确保服务器配置允许足够的文件描述符（ulimit -n）
- 监控服务器CPU、内存、网络使用情况

---

*Document generated according to ISO/IEC/IEEE 29119-3 standard*
