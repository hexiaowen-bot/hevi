# Feature #1: Core Types and Errors - Implementation Plan

**Date**: 2025-03-17
**Feature ID**: 1
**Title**: Core Types and Errors
**Status**: In Progress

## Overview

实现 hevi 系统的基础核心类型、错误处理和事件总线系统。这是整个项目的基石，为后续所有模块提供共享类型和通信机制。

## Requirements

来自 feature-list.json 的验证步骤：

1. Given a Rust project setup, when defining DeviceId, TaskId, NodeId types, then they should be strongly typed wrappers around UUID
2. Given error scenarios, when using HeviError enum, then it should support thiserror derive and proper error chaining
3. Given domain events, when publishing DeviceConnected, TaskCompleted events, then EventBus should deliver to all subscribers

## Implementation Steps

### Step 1: Core Types Module (`types.rs`)

创建强类型的 ID 包装器：

- `DeviceId`: 设备唯一标识符
- `TaskId`: 任务唯一标识符
- `NodeId`: 集群节点唯一标识符
- `AgentId`: 执行代理唯一标识符
- `SubtaskId`: 子任务唯一标识符

所有 ID 类型应：
- 基于 UUID v4
- 实现 `Display`, `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`
- 实现 `Serialize`/`Deserialize`
- 提供 `new()` 构造函数
- 提供 `from_uuid()` 和 `as_uuid()` 转换方法

### Step 2: Error Handling Module (`error.rs`)

创建统一的错误类型：

- `HeviError`: 主错误枚举
  - `Validation`: 输入验证错误
  - `NotFound`: 资源未找到
  - `Connection`: 连接错误
  - `Authentication`: 认证失败
  - `Timeout`: 操作超时
  - `Internal`: 内部错误
  - `Io`: IO 错误（来自 std::io::Error）
  - `Storage`: 存储错误

使用 `thiserror` 派生宏实现：
- `Error` trait
- `Display` trait
- `From` 转换

### Step 3: Event System Module (`events.rs`)

实现发布-订阅事件总线：

- `Event`: 事件 trait，所有事件类型实现
- `EventBus`: 事件总线，管理订阅者
  - `subscribe()`: 订阅特定事件类型
  - `publish()`: 发布事件到所有订阅者
  - `unsubscribe()`: 取消订阅

核心事件类型：
- `DeviceConnected`: 设备连接事件
- `DeviceDisconnected`: 设备断开事件
- `TaskCreated`: 任务创建事件
- `TaskCompleted`: 任务完成事件
- `TaskFailed`: 任务失败事件

### Step 4: 模块导出 (`lib.rs`)

在 lib.rs 中组织模块：
- `pub mod types`
- `pub mod error`
- `pub mod events`

导出常用类型：
- `pub use types::*`
- `pub use error::HeviError`
- `pub use events::*`

## Test Strategy

### Unit Tests

1. **ID 类型测试**
   - 测试 ID 生成唯一性
   - 测试序列化/反序列化
   - 测试 Display 格式化
   - 测试相等性比较

2. **错误类型测试**
   - 测试错误消息格式化
   - 测试错误链（source）
   - 测试 From 转换

3. **事件总线测试**
   - 测试单订阅者接收事件
   - 测试多订阅者接收事件
   - 测试取消订阅
   - 测试异步事件传递

## Files to Create

1. `crates/hevi-core/src/types.rs` - 核心类型定义
2. `crates/hevi-core/src/error.rs` - 错误处理
3. `crates/hevi-core/src/events.rs` - 事件系统
4. `crates/hevi-core/src/lib.rs` - 模块组织

## Acceptance Criteria

- [ ] 所有 ID 类型都是 UUID 的强类型包装器
- [ ] HeviError 支持 thiserror 和错误链
- [ ] EventBus 能正确传递事件给所有订阅者
- [ ] 单元测试覆盖率 >= 80%
- [ ] 分支覆盖率 >= 70%
- [ ] 变异测试分数 >= 70%
- [ ] 所有测试通过

## Design Compliance

符合设计文档 3.4 节的技术栈选择：
- 使用 `uuid` crate 进行 UUID 处理
- 使用 `thiserror` 进行错误类型定义
- 使用 `serde` 进行序列化
- 使用 `tokio` 进行异步运行时

