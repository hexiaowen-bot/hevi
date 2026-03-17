# Feature #4: Device Discovery - Implementation Plan

**Date**: 2025-03-17  
**Feature ID**: 4  
**Category**: device  
**Priority**: high  
**Status**: In Progress  
**Dependencies**: [1, 2] ✓

## Overview

实现网络扫描功能，发现本地网络中的 OpenFang 设备。支持并发探测、设备信息提取和非 OpenFang 设备过滤。

## Verification Steps (from feature-list.json)

1. **性能要求**: Given a /24 subnet, when scanning with 50 concurrent probes, then discovery should complete within 30 seconds
2. **设备识别**: Given a responsive device on port 80/22, when probing, then DeviceInfo should be extracted with correct model and firmware
3. **设备过滤**: Given a non-OpenFang device, when validating, then it should be filtered out from results

## Architecture

### Crate Structure
```
crates/hevi-device/
├── Cargo.toml
└── src/
    ├── lib.rs              # 模块导出
    ├── discovery.rs        # 设备发现逻辑
    ├── scanner.rs          # 网络扫描器
    ├── probe.rs            # 端口探测
    └── device_info.rs      # 设备信息提取
```

### Dependencies
- `tokio` - 异步运行时
- `hevi-core` - 核心类型和 EventBus
- `hevi-storage` - 设备存储
- `reqwest` - HTTP 客户端
- `serde_json` - JSON 解析

## Implementation Tasks

### Task 1: Crate Setup
- [ ] Create `crates/hevi-device/Cargo.toml`
- [ ] Add `hevi-device` to workspace `Cargo.toml`
- [ ] Setup basic `src/lib.rs`

### Task 2: DeviceInfo Structure
- [ ] Define `DeviceInfo` struct with fields:
  - `ip_address: String`
  - `mac_address: Option<String>`
  - `model: String`
  - `firmware_version: String`
  - `is_openfang: bool`
- [ ] Implement validation method `is_valid_openfang()`

### Task 3: Network Scanner
- [ ] Define `NetworkScanner` struct
- [ ] Implement `scan_subnet(subnet: &str, concurrency: usize)`
- [ ] Generate IP range from CIDR notation (/24)
- [ ] Use semaphore for concurrency control (50 max)

### Task 4: Port Probe
- [ ] Define `PortProbe` struct
- [ ] Implement `probe_port(ip: &str, port: u16)` for TCP connect
- [ ] Timeout: 2 seconds per probe
- [ ] Return connection success/failure

### Task 5: Device Prober
- [ ] Define `DeviceProber` struct
- [ ] Implement `probe_device(ip: &str)`
- [ ] Try ports: 80 (HTTP), 22 (SSH)
- [ ] For HTTP: send request, parse response for OpenFang identifier
- [ ] Extract model and firmware from response

### Task 6: Discovery Service
- [ ] Define `DiscoveryService` struct
- [ ] Orchestrate scan + probe flow
- [ ] Filter non-OpenFang devices
- [ ] Emit `DeviceDiscovered` events via EventBus
- [ ] Save discovered devices to storage

### Task 7: Performance Tests
- [ ] Test /24 subnet scan completes within 30 seconds
- [ ] Test 50 concurrent probes
- [ ] Test with mock devices

## Files to Create

### New Files
- `crates/hevi-device/Cargo.toml`
- `crates/hevi-device/src/lib.rs`
- `crates/hevi-device/src/discovery.rs`
- `crates/hevi-device/src/scanner.rs`
- `crates/hevi-device/src/probe.rs`
- `crates/hevi-device/src/device_info.rs`

### Modified Files
- `Cargo.toml` (add workspace member)

## Acceptance Criteria

- [ ] All 3 verification steps pass
- [ ] Coverage gates met (line ≥80%, branch ≥70%)
- [ ] Mutation score ≥70%
- [ ] Clippy clean (no warnings)
- [ ] Example code demonstrating usage
