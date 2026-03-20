# System Test Cases - Feature #22: gRPC Cluster API

**Feature ID**: 22  
**Feature Title**: gRPC Cluster API  
**Category**: cluster  
**Priority**: medium  
**Date**: 2025-03-20  
**Standard**: ISO/IEC/IEEE 29119-3  
**Related Requirements**: CM-FR-002, AI-FR-002, IFR-COM-002  
**Dependencies**: [20]

---

## Document Control

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | 2025-03-20 | System | Initial ST case document |

---

## Test Case Summary

| Category | Count | Description |
|----------|-------|-------------|
| FUNC (Functional) | 3 | Happy path and error path testing |
| BNDRY (Boundary) | 2 | Edge cases and limits |
| PERF (Performance) | 1 | Streaming and timing requirements |
| **Total** | **6** | |

---

## Test Case: ST-FUNC-022-001 - RequestVote RPC

**Case ID**: ST-FUNC-022-001  
**Category**: FUNC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 1

### Objective
Verify that calling RequestVote RPC returns VoteResponse with correct term and vote granted status.

### Preconditions
- 3-node cluster is running
- gRPC clients are configured for inter-node communication
- Current term is known
- Node roles are documented

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Create gRPC client connection to node2 | Connection established |
| 2 | Send RequestVote with current_term=1, candidate_id=node1 | Request sent successfully |
| 3 | Receive VoteResponse from node2 | Response received within 1 second |
| 4 | Verify response contains term field | term equals current cluster term |
| 5 | Verify vote_granted field | vote_granted is boolean type |
| 6 | Send RequestVote with higher term (current_term+1) | Node2 updates term and grants vote |
| 7 | Send second RequestVote from different candidate | vote_granted=false (already voted) |
| 8 | Verify response includes last_log_index | Field present and correct type |
| 9 | Verify response includes last_log_term | Field present and correct type |

### Postconditions
- RequestVote RPC functions correctly
- Voting logic follows Raft protocol

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-022-001 | AI-FR-002 | 1 | PENDING |

---

## Test Case: ST-FUNC-022-002 - AppendEntries Streaming

**Case ID**: ST-FUNC-022-002  
**Category**: FUNC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 2

### Objective
Verify that streaming AppendEntries to Follower results in entries being appended and success response returned.

### Preconditions
- 3-node cluster is running with node1 as Leader
- gRPC client can connect to Follower nodes
- Log entries are available for replication

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Connect gRPC client to node2 (Follower) | Connection established |
| 2 | Create AppendEntries stream with 10 log entries | Stream created successfully |
| 3 | Send entries sequentially via stream | Each entry sent and acknowledged |
| 4 | Verify Follower acknowledges each entry | Success response for valid entries |
| 5 | Check entries are appended to Follower log | Log index increases on node2 |
| 6 | Verify commit_index is updated | node2's commit_index advances |
| 7 | Test with empty heartbeat (no entries) | Follower returns success, term updated |
| 8 | Test with mismatched prev_log_index | Follower returns false with correct hint |
| 9 | Verify state machine application | Entries applied to state machine |

### Postconditions
- Log replication works correctly
- Follower acknowledges properly
- State machine stays synchronized

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-022-002 | AI-FR-002 | 2 | PENDING |

---

## Test Case: ST-FUNC-022-003 - InstallSnapshot Streaming

**Case ID**: ST-FUNC-022-003  
**Category**: FUNC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 3

### Objective
Verify that InstallSnapshot RPC streams large snapshot data in chunks and applies atomically.

### Preconditions
- 3-node cluster is running
- Large snapshot exists (100MB+)
- Snapshot chunk size is configured (e.g., 1MB chunks)
- Target Follower node is available

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Generate large snapshot on Leader | Snapshot created successfully |
| 2 | Identify lagging Follower needing snapshot | node2 identified as target |
| 3 | Initiate InstallSnapshot RPC to node2 | RPC call started |
| 4 | Stream snapshot in chunks | Data streamed in configured chunk sizes |
| 5 | Monitor chunk transfer progress | Each chunk acknowledged by Follower |
| 6 | Verify all chunks received by Follower | Chunk count matches expected |
| 7 | Verify snapshot is applied atomically | node2 state matches Leader snapshot |
| 8 | Check Follower can resume normal operation | node2 accepts new AppendEntries |
| 9 | Verify snapshot metadata is correct | term and index match source |

### Postconditions
- Snapshot transferred successfully
- Follower state is consistent
- No data corruption during transfer

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-022-003 | AI-FR-002 | 3 | PENDING |

---

## Test Case: ST-BNDRY-022-004 - RPC Timeout Handling

**Case ID**: ST-BNDRY-022-004  
**Category**: BNDRY  
**Test Type**: Real  
**Priority**: Medium  
**Related Verification Step**: N/A

### Objective
Verify that RPC calls handle timeouts and network failures gracefully.

### Preconditions
- 3-node cluster is running
- Network partition capability available
- RPC timeout is configured (e.g., 5 seconds)

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Establish gRPC connection to node2 | Connection active |
| 2 | Send normal RequestVote RPC | Response received promptly |
| 3 | Create network partition to isolate node2 | node2 becomes unreachable |
| 4 | Send RequestVote RPC to node2 | Request times out after configured duration |
| 5 | Verify timeout error is returned | Error indicates timeout/deadline exceeded |
| 6 | Restore network connectivity | node2 becomes reachable |
| 7 | Retry RequestVote RPC | Request succeeds |
| 8 | Test with extremely slow network (latency > timeout) | Request times out appropriately |
| 9 | Verify no resource leaks after timeouts | System resources properly released |

### Postconditions
- Timeout handling works correctly
- System remains stable after timeouts
- Resources are properly managed

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-BNDRY-022-004 | AI-FR-002 | N/A | PENDING |

---

## Test Case: ST-BNDRY-022-005 - Malformed RPC Requests

**Case ID**: ST-BNDRY-022-005  
**Category**: BNDRY  
**Test Type**: Real  
**Priority**: Medium  
**Related Verification Step**: N/A

### Objective
Verify that malformed or invalid RPC requests are handled gracefully without crashing the service.

### Preconditions
- 3-node cluster is running
- gRPC client capable of sending malformed requests
- Test environment is isolated

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Send RequestVote with missing required fields | Returns INVALID_ARGUMENT error |
| 2 | Send RequestVote with invalid term value (negative) | Returns validation error |
| 3 | Send AppendEntries with corrupted log data | Error response, no panic |
| 4 | Send InstallSnapshot with mismatched metadata | Error with descriptive message |
| 5 | Send request to non-existent service method | Returns UNIMPLEMENTED error |
| 6 | Send request with invalid protobuf encoding | Returns INTERNAL or UNKNOWN error |
| 7 | Send extremely large request (> max message size) | Returns RESOURCE_EXHAUSTED error |
| 8 | Verify server remains operational | Subsequent valid requests succeed |
| 9 | Check error logs for appropriate entries | Errors logged with context |

### Postconditions
- Invalid requests are rejected safely
- Service remains stable
- Error messages are informative

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-BNDRY-022-005 | AI-FR-002 | N/A | PENDING |

---

## Test Case: ST-PERF-022-006 - gRPC Streaming Performance

**Case ID**: ST-PERF-022-006  
**Category**: PERF  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 2

### Objective
Verify that gRPC streaming operations meet performance requirements for cluster synchronization.

### Preconditions
- 3-node cluster is running with node1 as Leader
- Performance monitoring tools available
- Network bandwidth is at least 1Gbps

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Measure baseline AppendEntries latency | Baseline recorded (should be < 10ms) |
| 2 | Stream 1000 log entries to Follower | All entries streamed successfully |
| 3 | Measure total time for 1000 entries | Time <= 5 seconds |
| 4 | Calculate throughput | Throughput >= 200 entries/second |
| 5 | Test concurrent streaming to multiple Followers | Both Followers receive data simultaneously |
| 6 | Measure InstallSnapshot throughput for 100MB snapshot | Transfer completes in <= 30 seconds |
| 7 | Calculate snapshot transfer rate | Rate >= 3 MB/second |
| 8 | Monitor CPU usage during streaming | CPU usage remains < 50% |
| 9 | Verify no memory leaks during extended streaming | Memory usage stable over time |

### Acceptance Criteria
- AppendEntries latency < 10ms for small batches
- Log replication throughput >= 200 entries/second
- Snapshot transfer rate >= 3 MB/second
- No significant resource leaks

### Postconditions
- Performance requirements validated
- Cluster can handle high load

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-PERF-022-006 | PERF-NFR-002 | 2 | PENDING |

---

## Traceability Matrix

| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-022-001 | AI-FR-002 | 1 | PENDING |
| ST-FUNC-022-002 | AI-FR-002 | 2 | PENDING |
| ST-FUNC-022-003 | AI-FR-002 | 3 | PENDING |
| ST-BNDRY-022-004 | AI-FR-002 | N/A | PENDING |
| ST-BNDRY-022-005 | AI-FR-002 | N/A | PENDING |
| ST-PERF-022-006 | PERF-NFR-002 | 2 | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Title | Category | Status | Executed By | Date | Result |
|---------|-------|----------|--------|-------------|------|--------|
| ST-FUNC-022-001 | RequestVote RPC | FUNC | NOT_EXECUTED | - | - | PENDING |
| ST-FUNC-022-002 | AppendEntries Streaming | FUNC | NOT_EXECUTED | - | - | PENDING |
| ST-FUNC-022-003 | InstallSnapshot Streaming | FUNC | NOT_EXECUTED | - | - | PENDING |
| ST-BNDRY-022-004 | RPC Timeout Handling | BNDRY | NOT_EXECUTED | - | - | PENDING |
| ST-BNDRY-022-005 | Malformed RPC Requests | BNDRY | NOT_EXECUTED | - | - | PENDING |
| ST-PERF-022-006 | gRPC Streaming Performance | PERF | NOT_EXECUTED | - | - | PENDING |

---

## Sign-off

| Role | Name | Date | Signature |
|------|------|------|-----------|
| Test Engineer | - | - | - |
| Developer | - | - | - |
| QA Lead | - | - | - |

---

**Document Control**:  
**Version**: 1.0  
**Template**: ISO/IEC/IEEE 29119-3  
**Next Review**: Upon feature modification or requirement change
