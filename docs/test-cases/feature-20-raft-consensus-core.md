# System Test Cases - Feature #20: Raft Consensus Core

**Feature ID**: 20  
**Feature Title**: Raft Consensus Core  
**Category**: cluster  
**Priority**: medium  
**Date**: 2025-03-20  
**Standard**: ISO/IEC/IEEE 29119-3  
**Related Requirements**: CM-FR-002, CM-FR-003, PERF-NFR-002, REL-NFR-003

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
| PERF (Performance) | 1 | Timing requirements and failover speed |
| **Total** | **6** | |

---

## Test Case: ST-FUNC-020-001 - Leader Election on Failure

**Case ID**: ST-FUNC-020-001  
**Category**: FUNC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 1

### Objective
Verify that when the Leader node fails in a 3-node cluster, a new Leader is elected within 5 seconds.

### Preconditions
- 3-node cluster is running (nodes: node1, node2, node3)
- node1 is the current Leader
- Cluster is in healthy state with all nodes connected
- Monitoring tools are available to track leader transitions

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Query current cluster state via `GET /api/v1/cluster/leader` | Returns node1 as Leader with term N |
| 2 | Verify all nodes show consistent leader via `GET /api/v1/cluster/nodes` | All nodes report node1 as Leader |
| 3 | Simulate Leader failure: kill node1 process | node1 stops responding to heartbeats |
| 4 | Wait for 5 seconds | Time window for election completion |
| 5 | Query new cluster leader via `GET /api/v1/cluster/leader` | Returns either node2 or node3 as new Leader with term N+1 |
| 6 | Verify all remaining nodes agree on new leader | node2 and node3 show same Leader |
| 7 | Check cluster logs for election events | Log entries show RequestVote and vote granted messages |
| 8 | Verify term increment | New term is greater than previous term N |

### Postconditions
- New Leader is elected and functioning
- Cluster continues to accept write operations
- node1 is marked as offline

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-020-001 | CM-FR-003 | 1 | PENDING |

---

## Test Case: ST-FUNC-020-002 - Log Replication Majority

**Case ID**: ST-FUNC-020-002  
**Category**: FUNC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 2

### Objective
Verify that when writing a log entry on the Leader node, the entry is replicated to the majority of nodes before acknowledgment.

### Preconditions
- 3-node cluster is running with node1 as Leader
- All nodes are connected and healthy
- Log replication is configured with default settings
- Test client has write access to cluster

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Connect to Leader node1 via gRPC | Connection established successfully |
| 2 | Submit write operation: `ReplicateLog` with test payload | Request accepted by Leader |
| 3 | Monitor AppendEntries RPC calls from Leader to Followers | Leader sends entries to node2 and node3 |
| 4 | Verify Followers acknowledge entries | Both node2 and node3 return success responses |
| 5 | Check that write is acknowledged to client | Client receives success response with commit index |
| 6 | Query log state on node2 via cluster API | Entry exists in node2's log |
| 7 | Query log state on node3 via cluster API | Entry exists in node3's log |
| 8 | Verify commit index is updated | Leader's commit_index >= entry index |

### Postconditions
- Log entry is committed on Leader
- Entry is replicated to at least 2 nodes (majority in 3-node cluster)
- Cluster state is consistent across nodes

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-020-002 | CM-FR-002 | 2 | PENDING |

---

## Test Case: ST-FUNC-020-003 - Network Partition Recovery

**Case ID**: ST-FUNC-020-003  
**Category**: FUNC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 3

### Objective
Verify that when a network partition heals, nodes synchronize logs and converge to the same state.

### Preconditions
- 3-node cluster is running with node1 as Leader
- All nodes have initial synchronized state
- Network partition capability is available (iptables/nftables)
- State machine has some data entries

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Record current cluster state and log index | Baseline state documented |
| 2 | Create network partition: isolate node3 from node1,node2 | node3 cannot communicate with other nodes |
| 3 | Submit write operations to Leader (node1) | Writes accepted and replicated to node2 |
| 4 | Wait for 10 seconds | Partition persists, node3 falls behind |
| 5 | Verify node1 and node2 have new entries | Log index increased on connected nodes |
| 6 | Verify node3 is behind | node3's log index < node1's log index |
| 7 | Heal network partition: restore connectivity | All nodes can communicate again |
| 8 | Wait for 5 seconds | Allow time for synchronization |
| 9 | Query log state on all nodes | All nodes show same log index and entries |
| 10 | Verify state machine consistency | State machine data is identical across all nodes |
| 11 | Check for log reconciliation in logs | Log shows AppendEntries with matching indices |

### Postconditions
- All nodes have consistent log state
- State machine is synchronized across cluster
- Cluster resumes normal operation

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-020-003 | CM-FR-002 | 3 | PENDING |

---

## Test Case: ST-BNDRY-020-004 - Single Node Cluster Operation

**Case ID**: ST-BNDRY-020-004  
**Category**: BNDRY  
**Test Type**: Real  
**Priority**: Medium  
**Related Verification Step**: N/A

### Objective
Verify cluster behavior with minimal configuration - single node cluster (edge case).

### Preconditions
- Single node cluster is running (node1 only)
- Node is configured as standalone cluster

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Query cluster leader via `GET /api/v1/cluster/leader` | Returns node1 as Leader |
| 2 | Verify node considers itself Leader | `is_leader()` returns true |
| 3 | Submit write operation to the node | Operation succeeds immediately |
| 4 | Verify log entry is committed | Entry has commit_index set |
| 5 | Query log replication status | Shows local replication only |
| 6 | Attempt to add second node | Join operation should succeed |

### Postconditions
- Single node operates as Leader
- Writes are committed locally
- System can scale to multi-node

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-BNDRY-020-004 | CM-FR-001 | N/A | PENDING |

---

## Test Case: ST-BNDRY-020-005 - Split Brain Prevention

**Case ID**: ST-BNDRY-020-005  
**Category**: BNDRY  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: N/A

### Objective
Verify that split brain scenario is prevented when network partition creates two subsets of nodes.

### Preconditions
- 5-node cluster is running (for clear majority demonstration)
- node1 is current Leader
- All nodes are initially connected

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Create partition: {node1, node2} | {node3, node4, node5} | Two network partitions created |
| 2 | Wait for election timeout (5 seconds) | Partitions may attempt elections |
| 3 | Query leaders in partition A (node1, node2) | node1 remains Leader (has quorum from original state) |
| 4 | Query leaders in partition B (node3, node4, node5) | Either node3, node4, or node5 becomes Leader (majority of 5) |
| 5 | Attempt write in partition A | Write fails or is not committed (no majority) |
| 6 | Attempt write in partition B | Write succeeds (has 3 nodes = majority of 5) |
| 7 | Heal partition and wait for convergence | Only one Leader remains, logs consistent |
| 8 | Verify no conflicting entries | State machine converges to single valid state |

### Postconditions
- Split brain is resolved automatically
- Only one valid Leader exists after healing
- Data consistency is maintained

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-BNDRY-020-005 | CM-FR-002 | N/A | PENDING |

---

## Test Case: ST-PERF-020-006 - Leader Election Timing

**Case ID**: ST-PERF-020-006  
**Category**: PERF  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 1

### Objective
Verify that leader election completes within 5 seconds after Leader failure.

### Preconditions
- 3-node cluster is running with node1 as Leader
- Timing measurement tools available (time command or timestamps)
- Heartbeat interval is 100ms (default)
- Election timeout is 300-500ms (randomized)

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Record timestamp T0 before failure | Baseline timestamp captured |
| 2 | Kill Leader node1 process | node1 stops immediately |
| 3 | Monitor cluster status every 100ms | Track when new leader is detected |
| 4 | Record timestamp T1 when new leader is reported | Election completion time |
| 5 | Calculate election time: T1 - T0 | Duration is <= 5 seconds |
| 6 | Repeat test 5 times | Collect timing statistics |
| 7 | Calculate average election time | Average is <= 3 seconds |
| 8 | Verify max election time | Maximum observed time is <= 5 seconds |
| 9 | Check 95th percentile | P95 <= 4 seconds |

### Acceptance Criteria
- Election completes within 5 seconds (100% of cases)
- Average election time is under 3 seconds
- No election takes longer than 5 seconds

### Postconditions
- Timing requirements are validated
- Cluster meets performance SLA

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-PERF-020-006 | PERF-NFR-002 | 1 | PENDING |

---

## Traceability Matrix

| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-020-001 | CM-FR-003 | 1 | PENDING |
| ST-FUNC-020-002 | CM-FR-002 | 2 | PENDING |
| ST-FUNC-020-003 | CM-FR-002 | 3 | PENDING |
| ST-BNDRY-020-004 | CM-FR-001 | N/A | PENDING |
| ST-BNDRY-020-005 | CM-FR-002 | N/A | PENDING |
| ST-PERF-020-006 | PERF-NFR-002 | 1 | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Title | Category | Status | Executed By | Date | Result |
|---------|-------|----------|--------|-------------|------|--------|
| ST-FUNC-020-001 | Leader Election on Failure | FUNC | NOT_EXECUTED | - | - | PENDING |
| ST-FUNC-020-002 | Log Replication Majority | FUNC | NOT_EXECUTED | - | - | PENDING |
| ST-FUNC-020-003 | Network Partition Recovery | FUNC | NOT_EXECUTED | - | - | PENDING |
| ST-BNDRY-020-004 | Single Node Cluster Operation | BNDRY | NOT_EXECUTED | - | - | PENDING |
| ST-BNDRY-020-005 | Split Brain Prevention | BNDRY | NOT_EXECUTED | - | - | PENDING |
| ST-PERF-020-006 | Leader Election Timing | PERF | NOT_EXECUTED | - | - | PENDING |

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
