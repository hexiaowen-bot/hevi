# hevi — Design Document

**Date**: 2025-03-16  
**Status**: Approved  
**SRS Reference**: docs/plans/2025-03-16-hevi-srs.md  
**UCD Reference**: docs/plans/2025-03-16-hevi-ucd.md  
**Template**: docs/templates/design-template.md

---

## 1. Design Drivers

### 1.1 Key SRS Inputs

**Functional Scope**:
- 42 Functional Requirements across 7 modules (DM, TS, AS, CM, WV, AI, ST)
- 27 Non-Functional Requirements (performance, reliability, security, etc.)
- 5 Hard Constraints (Rust, single binary, SQLite, Leptos, gRPC)

**NFR Thresholds**:
- Performance: 100 concurrent devices (single node), 500+ (cluster)
- Response Time: API < 200ms (P95), Web page < 3s
- Availability: >= 99.9%
- Recovery: < 30s failover time

**Constraints**:
- CON-001: Core system must use Rust
- CON-002: Single binary deployment, no external runtime dependencies
- CON-003: SQLite as default storage
- CON-004: Leptos + WASM for Web frontend
- CON-005: gRPC + Protocol Buffers for cluster communication

**User Personas**:
- System Administrators (advanced): need detailed monitoring, cluster management
- Device Operations Engineers (intermediate): need intuitive UI, batch operations
- Developers/Integrators (advanced): need API access, SDK
- Security Auditors (intermediate): need audit logs, compliance reports

### 1.2 Design Principles

1. **Modularity**: Clear boundaries between 7 functional modules
2. **Testability**: Each component independently testable
3. **Scalability**: Support both single-node and cluster modes
4. **Reliability**: Fault tolerance, automatic recovery
5. **Performance**: Meet all NFR thresholds through efficient architecture

---

## 2. Approach Selection

### 2.1 Alternatives Considered

**Approach A: Monolithic Single-Crate**
- Single crate with internal modules
- Simplest build, best LTO optimization
- Risk of tight coupling, harder to test independently

**Approach B: Workspace Multi-Crate (Selected)**
- 10 independent crates with clear boundaries
- Compile-time enforcement of module isolation
- Parallel compilation, independent testing
- Can still produce single binary

**Approach C: Microservice Multi-Process**
- Runtime separation into multiple processes
- Violates CON-002 (single binary constraint)
- Rejected due to constraint violation

### 2.2 Selected Approach: Workspace Multi-Crate

**Justification**:
- Meets CON-002: Can build single binary via workspace or unified main
- Enforces modularity: Crate boundaries prevent accidental coupling
- Enables parallel development: Team members work on different crates
- Supports testing: Each crate testable in isolation
- Future-proof: Can evolve to multi-binary if needed later

**NFR Impact**:
- Performance: Zero runtime overhead (static linking)
- Reliability: Module isolation prevents error propagation
- Maintainability: Clear boundaries reduce technical debt

---

## 3. Architecture

### 3.1 Architecture Overview

hevi采用分层架构设计，包含以下核心层次：

1. **Presentation Layer**: Web UI (Leptos/WASM) 和 CLI 工具
2. **API Layer**: REST API (Axum) 和 gRPC 服务 (Tonic)
3. **Service Layer**: 核心业务逻辑（设备管理、任务调度、Agent执行、集群协调）
4. **Core Layer**: 共享类型、事件总线、错误定义
5. **Data Layer**: SQLite 持久化、内存缓存

系统支持两种运行模式：
- **单节点模式**: 所有组件在一个进程中运行
- **集群模式**: 多个节点通过Raft协议协调，gRPC通信

### 3.2 Logical View

```mermaid
graph TB
    subgraph "Presentation Layer"
        WEB[Web UI<br/>Leptos/WASM]
        CLI[CLI Tool]
        API_CLIENT[API Clients]
    end
    
    subgraph "API Layer"
        REST[REST API<br/>Axum]
        GRPC[gRPC Service<br/>Tonic]
        WS[WebSocket]
    end
    
    subgraph "Service Layer"
        DM[Device Manager]
        TS[Task Scheduler]
        AS[Agent Swarm]
        CM[Cluster Manager]
    end
    
    subgraph "Core Layer"
        CORE[Core Types<br/>Errors, Events]
        BUS[Event Bus]
    end
    
    subgraph "Data Layer"
        STORE[Storage Layer<br/>SQLite]
        CACHE[In-Memory Cache]
    end
    
    WEB --> REST
    WEB --> WS
    CLI --> REST
    API_CLIENT --> GRPC
    
    REST --> DM
    REST --> TS
    GRPC --> CM
    WS --> BUS
    
    DM --> CORE
    TS --> CORE
    AS --> CORE
    CM --> CORE
    
    DM --> STORE
    TS --> STORE
    CM --> STORE
    
    AS --> CACHE
    BUS --> CACHE
```

**层次职责**:

| 层次 | 职责 | 主要Crate |
|------|------|----------|
| Presentation | 用户交互、可视化 | hevi-web, hevi-cli |
| API | 协议处理、请求路由 | hevi-api |
| Service | 业务逻辑、工作流 | hevi-device, hevi-task, hevi-agent, hevi-cluster |
| Core | 共享抽象、基础设施 | hevi-core |
| Data | 持久化、缓存 | hevi-storage |

### 3.3 Component Diagram

```mermaid
graph LR
    subgraph "Client"
        BROWSER[Browser<br/>Leptos App]
        CLI[hevi-cli]
    end
    
    subgraph "hevi Server"
        API[API Gateway<br/>Axum]
        WS[WebSocket<br/>Manager]
        DM[Device<br/>Manager]
        TS[Task<br/>Scheduler]
        AS[Agent<br/>Pool]
        CM[Cluster<br/>Manager<br/>Raft]
        DB[(SQLite)]
    end
    
    subgraph "External"
        DEVICES[IoT Devices<br/>OpenFang]
    end
    
    BROWSER -->|HTTPS| API
    BROWSER -->|WSS| WS
    CLI -->|HTTPS| API
    
    API --> DM
    API --> TS
    API --> CM
    
    TS --> AS
    AS --> DM
    DM -->|SSH/HTTP| DEVICES
    
    DM --> DB
    TS --> DB
    CM --> DB
    
    CM -.->|Raft RPC| CM
    
    WS -.->|Push| BROWSER
```

**运行时组件**:

| 组件 | 技术 | 职责 |
|------|------|------|
| API Gateway | Axum | HTTP路由、认证、限流 |
| WebSocket Manager | tokio-tungstenite | 实时推送、状态同步 |
| Device Manager | tokio | 设备连接、命令执行 |
| Task Scheduler | tokio | 任务编排、状态机 |
| Agent Pool | tokio | 并行执行、负载均衡 |
| Cluster Manager | openraft | 共识、故障转移 |
| SQLite | sqlx | 数据持久化 |

### 3.4 Tech Stack Decisions

| 组件 | 选择 | 版本 | 理由 |
|------|------|------|------|
| 异步运行时 | Tokio | ^1.35 | Rust异步标准，生态完善 |
| Web框架 | Axum | ^0.7 | Tokio生态，性能优秀，类型安全 |
| 前端框架 | Leptos | ^0.6 | Rust原生，WASM输出，响应式 |
| gRPC | tonic | ^0.11 | Rust gRPC标准实现 |
| Protobuf | prost | ^0.12 | 代码生成，性能优秀 |
| 数据库 | sqlx | ^0.7 | 编译期SQL检查，异步 |
| SQLite | rusqlite | ^0.30 | 嵌入式，零配置 |
| Raft共识 | openraft | ^0.9 | 成熟实现，活跃维护 |
| CLI | clap | ^4.5 | 命令行解析标准 |
| 配置 | config | ^0.14 | 多源配置管理 |
| 日志 | tracing | ^0.1 | 结构化日志，可观测性 |
| 错误处理 | thiserror | ^1.0 | 错误类型定义 |
| 序列化 | serde | ^1.0 | 标准序列化 |
| UUID | uuid | ^1.6 | 全局唯一标识 |
| 时间 | chrono | ^0.4 | 日期时间处理 |

**NFR满足策略**:

| NFR | 策略 |
|-----|------|
| 并发100+设备 | Tokio异步运行时 + Agent池化 |
| API < 200ms | Axum高性能，SQLite连接池，缓存 |
| 可用性99.9% | Raft共识，自动故障转移 |
| 恢复<30s | 健康检查 + 快速重选举 |
| 单二进制 | Workspace静态链接 |

---

## 4. Key Feature Designs

### 4.1 Feature: Device Management (DM-FR-001 ~ DM-FR-008)

#### 4.1.1 Overview

设备管理模块负责IoT设备的发现、连接、监控、固件升级和远程命令执行。支持基于T10/T20的OpenFang设备，通过SSH/HTTP协议通信。

**SRS Trace**: DM-FR-001, DM-FR-002, DM-FR-003, DM-FR-004, DM-FR-005, DM-FR-006, DM-FR-007, DM-FR-008

#### 4.1.2 Class Diagram

```mermaid
classDiagram
    class DeviceManager {
        -devices: HashMap~DeviceId, Device~
        -discovery_service: DiscoveryService
        -connection_pool: ConnectionPool
        -event_bus: EventBus
        +discover_devices(subnet: IpNet) Stream~DeviceInfo~
        +connect_device(id: DeviceId, creds: Credentials) Result~Connection~
n        +disconnect_device(id: DeviceId)
        +get_device_status(id: DeviceId) DeviceStatus
        +execute_command(id: DeviceId, cmd: Command) Result~Output~
        +upgrade_firmware(id: DeviceId, fw: Firmware) Result~()~
        +configure_device(id: DeviceId, config: Config) Result~()~
    }
    
    class Device {
        +id: DeviceId
        +info: DeviceInfo
        +status: DeviceStatus
        +config: DeviceConfig
        +last_seen: DateTime
        +connection: Option~Connection~
        +update_status(status: DeviceStatus)
        +is_online() bool
    }
    
    class DiscoveryService {
        -scanner: NetworkScanner
        -discovery_timeout: Duration
        -probe_interval: Duration
        +scan_network(subnet: IpNet) Stream~DeviceInfo~
        +probe_device(ip: IpAddr) Option~DeviceInfo~
        +validate_device(info: DeviceInfo) bool
    }
    
    class ConnectionPool {
        -pool: HashMap~DeviceId, PooledConnection~
        -max_connections: usize
        -idle_timeout: Duration
        +get(id: DeviceId) Option~Connection~
        +put(id: DeviceId, conn: Connection)
        +cleanup_idle()
        +health_check()
    }
    
    class NetworkScanner {
        -port_list: Vec~u16~
        -concurrency: usize
        +scan_subnet(subnet: IpNet) Stream~IpAddr~
        +probe_port(ip: IpAddr, port: u16) bool
    }
    
    class DeviceConnector {
        -timeout: Duration
        +connect_ssh(ip: IpAddr, creds: SshCredentials) Result~SshConnection~
        +connect_http(ip: IpAddr, token: String) Result~HttpConnection~
        +authenticate(conn: Connection) Result~()~
    }
    
    DeviceManager --> Device : manages
    DeviceManager --> DiscoveryService : uses
    DeviceManager --> ConnectionPool : uses
    DiscoveryService --> NetworkScanner : uses
    ConnectionPool --> DeviceConnector : uses
```

#### 4.1.3 Sequence Diagram

```mermaid
sequenceDiagram
    participant User
    participant API as REST API
    participant DM as DeviceManager
    participant DS as DiscoveryService
    participant Scanner as NetworkScanner
    participant Pool as ConnectionPool
    participant Connector as DeviceConnector
    participant Device as IoT Device
    participant DB as SQLite
    
    User->>API: POST /devices/discover<br/>{subnet: "192.168.1.0/24"}
    API->>DM: discover_devices(subnet)
    DM->>DS: scan_network(subnet)
    
    loop 扫描子网
        DS->>Scanner: scan_subnet()
        Scanner->>Device: Probe (HTTP/SSH)
        alt 设备响应
            Device-->>Scanner: DeviceInfo
            Scanner-->>DS: Device discovered
            DS-->>DM: DeviceInfo
            DM->>DB: INSERT device
        else 无响应
            Scanner-->>DS: Timeout
        end
    end
    
    DS-->>DM: Discovery complete
    DM-->>API: Vec~DeviceInfo~
    API-->>User: 200 OK + device list
    
    User->>API: POST /devices/{id}/connect
    API->>DM: connect_device(id, creds)
    DM->>Connector: connect_ssh/connect_http
    Connector->>Device: Authenticate
    Device-->>Connector: Auth Success
    Connector-->>DM: Connection
    DM->>Pool: put(id, connection)
    Pool-->>DM: OK
    DM->>DB: UPDATE device status
    DM-->>API: Connection Established
    API-->>User: 200 OK
```

#### 4.1.4 Flow Diagram

```mermaid
flowchart TD
    A[开始发现] --> B{验证子网}
    B -->|无效| C[返回错误]
    B -->|有效| D[扫描子网]
    
    D --> E[探测IP范围]
    E --> F{设备响应?}
    F -->|否| G[记录超时]
    F -->|是| H[获取设备信息]
    H --> I{验证设备类型}
    I -->|不支持| J[跳过]
    I -->|支持| K[持久化设备]
    
    G --> L{扫描完成?}
    J --> L
    K --> L
    L -->|否| E
    L -->|是| M[返回结果]
    C --> N[结束]
    M --> N
    
    O[连接设备] --> P{设备存在?}
    P -->|否| Q[返回404]
    P -->|是| R{已连接?}
    R -->|是| S[返回现有连接]
    R -->|否| T{认证方式}
    
    T -->|SSH| U[建立SSH连接]
    T -->|Token| V[建立HTTP连接]
    
    U --> W{认证成功?}
    V --> W
    W -->|否| X[返回认证失败]
    W -->|是| Y[加入连接池]
    Y --> Z[更新设备状态]
    
    Q --> AA[结束]
    S --> AA
    X --> AA
    Z --> AA
```

#### 4.1.5 Design Notes

**设备发现策略**:
- 使用ICMP ping + 端口扫描（22/80/443）快速定位设备
- 对响应设备发送OpenFang识别请求
- 支持并发扫描，可配置并发度（默认50）
- 发现超时：30秒（满足DM-FR-001）

**连接管理**:
- 连接池维护活跃连接，避免重复握手
- 空闲连接超时：5分钟
- 自动健康检查：每30秒ping一次
- 连接断开时自动重连（最多3次）

**固件升级**:
- 支持断点续传（HTTP Range请求）
- 升级前自动备份配置
- 升级失败自动回滚
- 批量升级时限制并发数（默认10台）

**错误处理**:
- 网络超时：指数退避重试
- 认证失败：记录日志，通知用户
- 设备离线：标记状态，排队操作

---

### 4.2 Feature: Task Scheduling (TS-FR-001 ~ TS-FR-008)

#### 4.2.1 Overview

任务调度模块负责任务的创建、调度、执行和监控。支持并行执行到100+设备，具备依赖管理、超时控制、重试机制和取消回滚功能。

**SRS Trace**: TS-FR-001, TS-FR-002, TS-FR-003, TS-FR-004, TS-FR-005, TS-FR-006, TS-FR-007, TS-FR-008

#### 4.2.2 Class Diagram

```mermaid
classDiagram
    class TaskScheduler {
        -task_queue: PriorityQueue~Task~
        -running_tasks: HashMap~TaskId, RunningTask~
        -agent_pool: AgentPool
        -event_bus: EventBus
        -storage: Storage
        +submit_task(def: TaskDef) Result~TaskId~
        +cancel_task(id: TaskId) Result~()~
        +pause_task(id: TaskId) Result~()~
        +resume_task(id: TaskId) Result~()~
        +get_task_status(id: TaskId) TaskStatus
        +list_tasks(filter: TaskFilter) Vec~TaskSummary~
        +retry_failed_subtasks(id: TaskId) Result~()~
    }
    
    class Task {
        +id: TaskId
        +definition: TaskDef
        +status: TaskStatus
        +progress: Progress
        +created_at: DateTime
        +started_at: Option~DateTime~
        +completed_at: Option~DateTime~
        +subtasks: Vec~Subtask~
        +dependencies: Vec~TaskId~
        +can_start() bool
        +update_progress()
    }
    
    class TaskDef {
        +name: String
        +description: String
        +target_devices: Vec~DeviceId~
        +operations: Vec~Operation~
        +dependencies: Vec~TaskId~
        +timeout: Duration
        +retry_policy: RetryPolicy
        +priority: Priority
        +parallelism: usize
    }
    
    class Subtask {
        +id: SubtaskId
        +task_id: TaskId
        +device_id: DeviceId
        +operation: Operation
        +status: SubtaskStatus
        +result: Option~SubtaskResult~
        +retry_count: u32
        +started_at: Option~DateTime~
        +completed_at: Option~DateTime~
        +can_retry() bool
    }
    
    class AgentPool {
        -agents: HashMap~AgentId, Agent~
        -available: Vec~AgentId~
        -max_agents: usize
        +acquire_agent() Option~Agent~
        +release_agent(agent: Agent)
        +scale_agents(count: usize)
        +get_utilization() f64
    }
    
    class Agent {
        +id: AgentId
        +status: AgentStatus
        +current_subtask: Option~SubtaskId~
        +execute(subtask: Subtask) Future~SubtaskResult~
        +cancel()
        +health_check() bool
    }
    
    class RetryPolicy {
        +max_retries: u32
        +backoff_strategy: BackoffStrategy
        +retryable_errors: Vec~ErrorType~
        +calculate_delay(attempt: u32) Duration
    }
    
    TaskScheduler --> Task : manages
    TaskScheduler --> AgentPool : uses
    Task --> Subtask : contains
    Task --> TaskDef : defined_by
    TaskDef --> RetryPolicy : uses
    AgentPool --> Agent : manages
```

#### 4.2.3 Sequence Diagram

```mermaid
sequenceDiagram
    participant User
    participant API as REST API
    participant TS as TaskScheduler
    participant Queue as TaskQueue
    participant AgentPool as AgentPool
    participant Agent as Agent
    participant DM as DeviceManager
    participant DB as SQLite
    participant Bus as EventBus
    
    User->>API: POST /tasks<br/>{name, devices, operations}
    API->>TS: submit_task(def)
    TS->>TS: validate_task(def)
    TS->>DB: INSERT task
    TS->>Queue: enqueue(task)
    TS->>Bus: publish(TaskCreated)
    TS-->>API: TaskId
    API-->>User: 201 Created
    
    loop 调度循环
        TS->>Queue: dequeue_ready()
        Queue-->>TS: Task
        
        TS->>TS: decompose_to_subtasks()
        loop 每个子任务
            TS->>AgentPool: acquire_agent()
            AgentPool-->>TS: Agent
            
            TS->>Agent: execute(subtask)
            Agent->>DM: execute_command()
            DM-->>Agent: Result
            Agent-->>TS: SubtaskResult
            
            alt 成功
                TS->>DB: UPDATE subtask status=Success
            else 失败
                TS->>TS: check_retry_policy()
                alt 可重试
                    TS->>Queue: requeue(subtask, delay)
                else 不可重试
                    TS->>DB: UPDATE subtask status=Failed
                end
            end
            
            TS->>AgentPool: release_agent(Agent)
            TS->>Bus: publish(SubtaskCompleted)
        end
        
        TS->>TS: update_task_progress()
        TS->>DB: UPDATE task progress
        
        alt 所有子任务完成
            TS->>DB: UPDATE task status=Completed
            TS->>Bus: publish(TaskCompleted)
        end
    end
```

#### 4.2.4 Flow Diagram

```mermaid
flowchart TD
    A[提交任务] --> B{验证任务}
    B -->|无效| C[返回验证错误]
    B -->|有效| D[持久化任务]
    D --> E[检查依赖]
    
    E --> F{依赖满足?}
    F -->|否| G[加入等待队列]
    G --> H[监听依赖完成事件]
    H --> F
    F -->|是| I[分解为子任务]
    
    I --> J{获取Agent}
    J -->|无可用| K[排队等待]
    K --> J
    J -->|获取成功| L[分配子任务]
    
    L --> M[执行子任务]
    M --> N{执行结果}
    
    N -->|成功| O[更新进度]
    N -->|失败| P{可重试?}
    
    P -->|是| Q[计算退避延迟]
    Q --> R[延迟重试]
    R --> J
    P -->|否| S[标记失败]
    S --> T{需要回滚?}
    T -->|是| U[执行回滚操作]
    T -->|否| O
    U --> O
    
    O --> V{所有子任务完成?}
    V -->|否| J
    V -->|是| W[标记任务完成]
    W --> X[发送完成通知]
    
    C --> Y[结束]
    X --> Y
```

#### 4.2.5 Design Notes

**调度策略**:
- 优先级队列：高优先级任务优先执行
- 公平调度：防止单一用户独占资源
- 依赖解析：DAG拓扑排序确定执行顺序
- 资源限制：控制并发Agent数量

**Agent管理**:
- Agent池大小：默认100（可配置）
- Agent复用：减少创建开销
- 健康检查：定期检测Agent状态
- 动态扩缩容：根据负载调整

**重试机制**:
- 指数退避：1s, 2s, 4s, 8s...
- 最大重试：默认3次（可配置）
- 可重试错误：网络超时、临时失败
- 不可重试错误：认证失败、权限不足

**超时控制**:
- 任务级超时：默认10分钟
- 子任务级超时：默认30秒
- 优雅取消：发送SIGTERM，等待5秒后SIGKILL

---

### 4.3 Feature: Cluster Management (CM-FR-001 ~ CM-FR-006)

#### 4.3.1 Overview

集群管理模块基于Raft共识算法实现分布式协调，支持节点发现、主备故障转移、数据分片和集群扩缩容。

**SRS Trace**: CM-FR-001, CM-FR-002, CM-FR-003, CM-FR-004, CM-FR-005, CM-FR-006

#### 4.3.2 Class Diagram

```mermaid
classDiagram
    class ClusterManager {
        -node_id: NodeId
        -raft: RaftNode
        -membership: Membership
        -state_machine: StateMachine
        -grpc_server: GrpcServer
        -grpc_clients: HashMap~NodeId, GrpcClient~
        +join_cluster(seed: NodeAddr) Result~()~
        +leave_cluster() Result~()~
        +get_leader() Option~NodeId~
        +is_leader() bool
        +replicate_log(entry: LogEntry) Result~()~
        +handle_vote_request(req: VoteRequest) VoteResponse
        +handle_append_entries(req: AppendEntries) AppendResponse
    }
    
    class RaftNode {
        +role: RaftRole
        +term: u64
        +log: Vec~LogEntry~
        +commit_index: u64
        +last_applied: u64
        +voted_for: Option~NodeId~
        +next_index: HashMap~NodeId, u64~
        +match_index: HashMap~NodeId, u64~
        +become_candidate()
        +become_leader()
        +become_follower(term: u64)
        +append_entries(entries: Vec~LogEntry~)
        +commit_up_to(index: u64)
    }
    
    class Membership {
        -nodes: HashMap~NodeId, NodeInfo~
        -quorum: usize
        +add_node(node: NodeInfo)
        +remove_node(id: NodeId)
        +get_quorum() usize
        +is_member(id: NodeId) bool
        +get_alive_nodes() Vec~NodeId~
        +update_heartbeat(id: NodeId)
    }
    
    class StateMachine {
        -state: ClusterState
        -snapshot: Snapshot
        +apply(entry: LogEntry)
        +snapshot() Snapshot
        +restore(snapshot: Snapshot)
        +get(key: String) Value
        +set(key: String, value: Value)
    }
    
    class GrpcServer {
        -addr: SocketAddr
        +start() Result~()~
        +stop()
    }
    
    class GrpcClient {
        -node_id: NodeId
        -channel: Channel
        +request_vote(req: VoteRequest) Result~VoteResponse~
        +append_entries(req: AppendEntries) Result~AppendResponse~
        +install_snapshot(snapshot: Snapshot) Result~()~
    }
    
    class NodeInfo {
        +id: NodeId
        +addr: SocketAddr
        +role: RaftRole
        +last_heartbeat: DateTime
        +is_alive() bool
    }
    
    ClusterManager --> RaftNode : owns
    ClusterManager --> Membership : manages
    ClusterManager --> StateMachine : uses
    ClusterManager --> GrpcServer : serves
    ClusterManager --> GrpcClient : connects
    Membership --> NodeInfo : tracks
```

#### 4.3.3 Sequence Diagram - Leader Election

```mermaid
sequenceDiagram
    participant N1 as Node A<br/>Follower
    participant N2 as Node B<br/>Follower
    participant N3 as Node C<br/>Follower
    
    Note over N1,N3: Leader故障，心跳超时
    
    N1->>N1: 心跳超时
    N1->>N1: become_candidate()
    N1->>N1: term += 1
    
    N1->>N2: RequestVote<br/>{term: 2, candidate: A}
    N1->>N3: RequestVote<br/>{term: 2, candidate: A}
    
    N2->>N2: term < 2，更新term
    N2-->>N1: VoteGranted<br/>{term: 2, vote: true}
    
    N3->>N3: term < 2，更新term
    N3-->>N1: VoteGranted<br/>{term: 2, vote: true}
    
    N1->>N1: 获得多数票，成为Leader
    N1->>N1: become_leader()
    
    loop 心跳循环
        N1->>N2: AppendEntries<br/>{term: 2, leader: A}
        N1->>N3: AppendEntries<br/>{term: 2, leader: A}
        N2-->>N1: Success
        N3-->>N1: Success
    end
```

#### 4.3.4 Design Notes

**Raft配置**:
- 心跳间隔：100ms
- 选举超时：300-500ms（随机化）
- 日志复制：批量发送，异步确认
- 快照阈值：每10000条日志

**故障检测**:
- 心跳超时：3个周期无响应判定为故障
- 健康检查：TCP连接探测
- 自动剔除：故障节点从成员列表移除
- 优雅退出：节点主动离开前转移数据

**数据分片**:
- 一致性哈希：设备ID映射到节点
- 虚拟节点：每个物理节点100个虚拟节点
- 数据迁移：扩容时自动重新平衡
- 副本策略：每份数据3个副本

---

## 5. Data Model

```mermaid
erDiagram
    DEVICE {
        uuid id PK
        string name
        string ip_address
        string mac_address
        string device_type
        string firmware_version
        string status
        jsonb config
        datetime created_at
        datetime updated_at
        datetime last_seen
    }
    
    DEVICE_GROUP {
        uuid id PK
        string name
        string description
        datetime created_at
    }
    
    DEVICE_GROUP_MEMBER {
        uuid device_id FK
        uuid group_id FK
    }
    
    TASK {
        uuid id PK
        string name
        string description
        string status
        jsonb definition
        int progress_percent
        uuid created_by FK
        datetime created_at
        datetime started_at
        datetime completed_at
    }
    
    SUBTASK {
        uuid id PK
        uuid task_id FK
        uuid device_id FK
        string status
        jsonb operation
        jsonb result
        int retry_count
        datetime created_at
        datetime started_at
        datetime completed_at
    }
    
    TASK_DEPENDENCY {
        uuid task_id FK
        uuid depends_on_task_id FK
    }
    
    CLUSTER_NODE {
        uuid id PK
        string address
        string role
        string status
        int term
        datetime last_heartbeat
        datetime joined_at
    }
    
    RAFT_LOG {
        bigint index PK
        int term
        string command_type
        jsonb payload
        datetime created_at
    }
    
    USER {
        uuid id PK
        string username
        string password_hash
        string role
        string api_key
        datetime created_at
        datetime last_login
    }
    
    AUDIT_LOG {
        uuid id PK
        uuid user_id FK
        string action
        string resource_type
        uuid resource_id
        jsonb details
        string ip_address
        datetime created_at
    }
    
    NOTIFICATION {
        uuid id PK
        uuid user_id FK
        string type
        string title
        string message
        boolean is_read
        datetime created_at
    }
    
    DEVICE ||--o{ DEVICE_GROUP_MEMBER : "belongs_to"
    DEVICE_GROUP ||--o{ DEVICE_GROUP_MEMBER : "contains"
    TASK ||--|{ SUBTASK : "contains"
    DEVICE ||--o{ SUBTASK : "executed_on"
    TASK ||--o{ TASK_DEPENDENCY : "depends_on"
    USER ||--o{ TASK : "creates"
    USER ||--o{ AUDIT_LOG : "generates"
    USER ||--o{ NOTIFICATION : "receives"
```

**关键表说明**:

| 表名 | 用途 | 主要索引 |
|------|------|----------|
| device | 设备信息 | id, ip_address, status, last_seen |
| device_group | 设备分组 | id, name |
| task | 任务定义 | id, status, created_at |
| subtask | 子任务执行 | id, task_id, device_id, status |
| cluster_node | 集群节点 | id, status, last_heartbeat |
| raft_log | Raft日志 | index, term |
| user | 用户信息 | id, username, api_key |
| audit_log | 审计日志 | id, created_at, user_id |

---

## 6. API / Interface Design

### 6.1 REST API (OpenAPI 3.0)

**设备管理**:
```
GET    /api/v1/devices              # 列出设备（分页、过滤）
POST   /api/v1/devices/discover     # 触发设备发现
GET    /api/v1/devices/{id}         # 设备详情
PUT    /api/v1/devices/{id}         # 更新设备信息
DELETE /api/v1/devices/{id}         # 删除设备
POST   /api/v1/devices/{id}/connect # 连接设备
POST   /api/v1/devices/{id}/disconnect # 断开连接
POST   /api/v1/devices/{id}/execute # 执行命令
POST   /api/v1/devices/{id}/upgrade # 固件升级
GET    /api/v1/devices/{id}/logs    # 获取设备日志
```

**任务管理**:
```
GET    /api/v1/tasks                # 列出任务
POST   /api/v1/tasks                # 创建任务
GET    /api/v1/tasks/{id}           # 任务详情
DELETE /api/v1/tasks/{id}           # 删除任务
POST   /api/v1/tasks/{id}/cancel    # 取消任务
POST   /api/v1/tasks/{id}/pause     # 暂停任务
POST   /api/v1/tasks/{id}/resume    # 恢复任务
POST   /api/v1/tasks/{id}/retry     # 重试失败子任务
GET    /api/v1/tasks/{id}/logs      # 任务日志
GET    /api/v1/tasks/{id}/progress  # 实时进度（SSE）
```

**集群管理**:
```
GET    /api/v1/cluster/nodes         # 节点列表
POST   /api/v1/cluster/join          # 加入集群
POST   /api/v1/cluster/leave         # 离开集群
GET    /api/v1/cluster/status        # 集群状态
GET    /api/v1/cluster/leader        # 获取Leader
```

**用户管理**:
```
POST   /api/v1/auth/login            # 登录
POST   /api/v1/auth/logout           # 登出
GET    /api/v1/auth/me               # 当前用户
POST   /api/v1/auth/refresh          # 刷新Token
```

### 6.2 gRPC Services

```protobuf
syntax = "proto3";
package hevi;

service DeviceService {
  rpc Discover(DiscoverRequest) returns (stream DeviceInfo);
  rpc Connect(ConnectRequest) returns (Connection);
  rpc Disconnect(DisconnectRequest) returns (Empty);
  rpc Execute(stream Command) returns (stream Output);
  rpc StreamStatus(DeviceId) returns (stream DeviceStatus);
}

service TaskService {
  rpc SubmitTask(TaskDef) returns (Task);
  rpc CancelTask(TaskId) returns (Task);
  rpc StreamTaskStatus(TaskId) returns (stream TaskStatus);
  rpc GetTaskLogs(TaskId) returns (stream LogEntry);
}

service ClusterService {
  rpc JoinCluster(JoinRequest) returns (JoinResponse);
  rpc LeaveCluster(NodeId) returns (Empty);
  rpc ReplicateLog(stream LogEntry) returns (stream AppendResponse);
  rpc RequestVote(VoteRequest) returns (VoteResponse);
  rpc InstallSnapshot(stream SnapshotChunk) returns (Empty);
  rpc Heartbeat(HeartbeatRequest) returns (HeartbeatResponse);
}
```

**SRS Trace**: IFR-COM-001 (REST), IFR-COM-002 (gRPC), IFR-COM-003 (WebSocket)

---

## 7. UI/UX Approach

### 7.1 Frontend Architecture

**技术栈**:
- **Framework**: Leptos 0.6 (Rust) + WebAssembly
- **Styling**: Tailwind CSS (via CDN)
- **State Management**: Leptos Signals (fine-grained reactivity)
- **Routing**: Leptos Router
- **HTTP Client**: reqwasm (fetch API wrapper)
- **WebSocket**: wasm-bindgen + WebSocket API
- **Icons**: Lucide (WASM bindings)

**项目结构**:
```
hevi-web/
├── Cargo.toml
├── src/
│   ├── main.rs              # 应用入口，挂载到DOM
│   ├── app.rs               # 根组件，路由配置
│   ├── lib.rs               # 库导出
│   ├── pages/               # 页面组件
│   │   ├── mod.rs
│   │   ├── dashboard.rs     # 仪表板 (WV-FR-001)
│   │   ├── devices.rs       # 设备列表/详情
│   │   ├── device_topology.rs # 拓扑图 (WV-FR-003)
│   │   ├── tasks.rs         # 任务管理
│   │   ├── task_flow.rs     # 任务流程 (WV-FR-002)
│   │   ├── logs.rs          # 日志查看 (WV-FR-004)
│   │   ├── alerts.rs        # 告警中心 (WV-FR-005)
│   │   └── settings.rs      # 系统设置
│   ├── components/          # 可复用组件
│   │   ├── mod.rs
│   │   ├── layout/          # 布局组件
│   │   │   ├── sidebar.rs   # 侧边栏导航
│   │   │   ├── header.rs    # 顶部栏
│   │   │   └── page.rs      # 页面容器
│   │   ├── data/            # 数据展示
│   │   │   ├── data_card.rs # 数据卡片
│   │   │   ├── data_table.rs # 数据表格
│   │   │   ├── device_table.rs # 设备表格
│   │   │   ├── task_list.rs # 任务列表
│   │   │   └── status_badge.rs # 状态徽章
│   │   ├── visualization/   # 可视化
│   │   │   ├── topology_canvas.rs # 拓扑画布
│   │   │   ├── task_flow_graph.rs # 任务流程图
│   │   │   ├── log_viewer.rs # 日志查看器
│   │   │   └── charts.rs    # 图表组件
│   │   ├── forms/           # 表单组件
│   │   │   ├── input.rs
│   │   │   ├── select.rs
│   │   │   ├── button.rs
│   │   │   └── modal.rs
│   │   └── feedback/        # 反馈组件
│   │       ├── alert.rs
│   │       ├── toast.rs
│   │       ├── loading.rs
│   │       └── empty_state.rs
│   ├── api/                 # API客户端
│   │   ├── mod.rs
│   │   ├── client.rs        # HTTP客户端
│   │   ├── websocket.rs     # WebSocket管理
│   │   ├── devices.rs       # 设备API
│   │   ├── tasks.rs         # 任务API
│   │   └── cluster.rs       # 集群API
│   ├── state/               # 全局状态
│   │   ├── mod.rs
│   │   ├── auth.rs          # 认证状态
│   │   ├── devices.rs       # 设备状态
│   │   ├── tasks.rs         # 任务状态
│   │   └── notifications.rs # 通知状态
│   ├── types/               # 类型定义
│   │   ├── mod.rs
│   │   ├── device.rs
│   │   ├── task.rs
│   │   └── common.rs
│   └── utils/               # 工具函数
│       ├── mod.rs
│       ├── format.rs        # 格式化
│       ├── time.rs          # 时间处理
│       └── validation.rs    # 验证
└── index.html
```

### 7.2 UCD to Implementation Mapping

| UCD组件 | Leptos实现 | 文件路径 |
|---------|-----------|----------|
| 侧边栏导航 | `Sidebar` 组件 | `components/layout/sidebar.rs` |
| 顶部栏 | `Header` 组件 | `components/layout/header.rs` |
| 数据卡片 | `DataCard` 组件 | `components/data/data_card.rs` |
| 设备表格 | `DeviceTable` 组件 | `components/data/device_table.rs` |
| 拓扑节点 | `TopologyNode` + `TopologyCanvas` | `components/visualization/` |
| 日志查看器 | `LogViewer` 组件 | `components/visualization/log_viewer.rs` |
| 任务流程图 | `TaskFlowGraph` 组件 | `components/visualization/task_flow_graph.rs` |
| 按钮 | `Button` 组件 | `components/forms/button.rs` |
| 输入框 | `Input` 组件 | `components/forms/input.rs` |
| 模态框 | `Modal` 组件 | `components/forms/modal.rs` |
| 徽章 | `StatusBadge` 组件 | `components/data/status_badge.rs` |
| 警告提示 | `Alert` 组件 | `components/feedback/alert.rs` |
| 通知 | `Toast` 组件 | `components/feedback/toast.rs` |

### 7.3 Style Tokens Integration

**Tailwind配置** (通过CDN引入，使用自定义配置):
```javascript
// tailwind.config.js 等价配置
module.exports = {
  theme: {
    extend: {
      colors: {
        primary: {
          50: '#EFF6FF',
          100: '#DBEAFE',
          500: '#3B82F6',
          600: '#2563EB',
          700: '#1D4ED8',
          900: '#1E3A8A',
        },
        status: {
          online: '#22C55E',
          offline: '#9CA3AF',
          busy: '#F59E0B',
          error: '#EF4444',
        }
      },
      fontFamily: {
        sans: ['system-ui', '-apple-system', 'BlinkMacSystemFont', 'Segoe UI', 'Roboto', 'sans-serif'],
        mono: ['JetBrains Mono', 'Fira Code', 'SF Mono', 'Consolas', 'monospace'],
      },
    }
  }
}
```

**在Leptos中使用**:
```rust
// 使用Tailwind类
view! {
    <div class="bg-white rounded-lg shadow-sm border border-gray-200 p-5">
        <h2 class="text-xl font-semibold text-gray-900">{"设备列表"}</h2>
        <span class="inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium bg-green-100 text-green-800">
            {"在线"}
        </span>
    </div>
}
```

### 7.4 Responsive Strategy

**断点**:
- Desktop: >= 1280px (完整侧边栏，多列布局)
- Laptop: 1024px - 1279px (完整侧边栏，2列布局)
- Tablet: 768px - 1023px (折叠侧边栏，单列布局)
- Mobile: < 768px (不支持，显示提示)

**实现**:
```rust
// 使用Leptos响应式
let (sidebar_open, set_sidebar_open) = create_signal(true);
let is_mobile = use_media_query("(max-width: 1023px)");

// 自动折叠侧边栏
create_effect(move |_| {
    if is_mobile.get() {
        set_sidebar_open(false);
    }
});
```

---

## 8. Third-Party Dependencies

### 8.1 Core Dependencies

| Library | Version | Purpose | License | Compatibility |
|---------|---------|---------|---------|---------------|
| tokio | ^1.35 | Async runtime | MIT | Rust >= 1.70 |
| axum | ^0.7 | Web framework | MIT | tokio ^1.0 |
| leptos | ^0.6 | Frontend framework | MIT | Rust >= 1.75 |
| tonic | ^0.11 | gRPC framework | MIT | tokio ^1.0 |
| prost | ^0.12 | Protobuf codegen | Apache-2.0 | - |
| sqlx | ^0.7 | Async SQL | MIT/Apache-2.0 | tokio ^1.0 |
| openraft | ^0.9 | Raft consensus | MIT/Apache-2.0 | tokio ^1.0 |
| clap | ^4.5 | CLI parser | MIT/Apache-2.0 | - |
| config | ^0.14 | Configuration | MIT/Apache-2.0 | - |
| tracing | ^0.1 | Logging/Tracing | MIT | - |
| serde | ^1.0 | Serialization | MIT/Apache-2.0 | - |
| thiserror | ^1.0 | Error handling | MIT/Apache-2.0 | - |
| uuid | ^1.6 | UUID generation | Apache-2.0 | - |
| chrono | ^0.4 | Date/time | MIT/Apache-2.0 | - |

### 8.2 Web Frontend Dependencies

| Library | Version | Purpose | License |
|---------|---------|---------|---------|
| leptos_router | ^0.6 | Routing | MIT |
| leptos_meta | ^0.6 | Meta tags | MIT |
| reqwasm | ^0.5 | HTTP client | MIT/Apache-2.0 |
| wasm-bindgen | ^0.2 | JS interop | MIT/Apache-2.0 |
| js-sys | ^0.3 | Web APIs | MIT/Apache-2.0 |
| web-sys | ^0.3 | DOM bindings | MIT/Apache-2.0 |

### 8.3 Development Dependencies

| Library | Version | Purpose | License |
|---------|---------|---------|---------|
| tokio-test | ^0.4 | Async testing | MIT |
| criterion | ^0.5 | Benchmarking | MIT/Apache-2.0 |
| proptest | ^1.4 | Property testing | MIT/Apache-2.0 |
| mockall | ^0.12 | Mocking | MIT/Apache-2.0 |
| insta | ^1.34 | Snapshot testing | Apache-2.0 |

### 8.4 Dependency Graph

```mermaid
graph LR
    APP[hevi-app] --> CORE[hevi-core]
    APP --> API[hevi-api]
    APP --> CLI[hevi-cli]
    
    API --> DEVICE[hevi-device]
    API --> TASK[hevi-task]
    API --> CLUSTER[hevi-cluster]
    
    DEVICE --> CORE
    TASK --> CORE
    CLUSTER --> CORE
    
    DEVICE --> STORAGE[hevi-storage]
    TASK --> STORAGE
    CLUSTER --> STORAGE
    
    TASK --> AGENT[hevi-agent]
    AGENT --> DEVICE
    
    CLUSTER --> RAFT[openraft]
    STORAGE --> SQLX[sqlx]
    API --> AXUM[axum]
    API --> TONIC[tonic]
    
    WEB[hevi-web] --> LEPTOS[leptos]
    WEB --> API_CLIENT[reqwasm]
```

---

## 9. Testing Strategy

### 9.1 Test Pyramid

| Level | Type | Tool | Target | Coverage |
|-------|------|------|--------|----------|
| Unit | Crate tests | cargo test | Each crate | >= 80% |
| Integration | API tests | reqwest + tokio-test | API endpoints | >= 60% |
| Contract | Pact tests | pact-rs | Service interfaces | Core flows |
| E2E | Browser tests | Playwright | Web UI | Critical paths |
| Performance | Benchmarks | Criterion | Hot paths | Baseline |
| Load | Stress tests | k6/custom | API throughput | NFR targets |

### 9.2 Test Categories

**Unit Tests**:
- 每个模块的公共API
- 错误处理路径
- 边界条件
- Mock外部依赖

**Integration Tests**:
- API端点完整流程
- 数据库交互
- 跨模块协作

**E2E Tests** (Playwright):
- 用户登录流程
- 设备发现到执行任务
- 集群节点加入/故障转移

**Performance Tests**:
- 任务调度吞吐量
- 设备并发连接
- API响应时间基准

### 9.3 SRS Acceptance Criteria Mapping

| SRS Req | Test Type | Test Case |
|---------|-----------|-----------|
| DM-FR-001 (发现<30s) | Integration | test_discovery_performance |
| DM-FR-002 (连接>99%) | Integration | test_connection_reliability |
| TS-FR-002 (100并发) | Load | test_concurrent_task_execution |
| PERF-NFR-002 (API<200ms) | Performance | test_api_response_time |
| REL-NFR-001 (99.9%可用) | E2E | test_system_availability |

---

## 10. Deployment / Infrastructure

### 10.1 Deployment Modes

**单节点模式**:
```bash
# 直接运行
./hevi server --config hevi.toml

# 或使用systemd
systemctl start hevi
```

**集群模式**:
```bash
# 第一个节点（自动成为Leader）
./hevi server --node-id node1 --bind 0.0.0.0:8080

# 加入集群
./hevi server --node-id node2 --bind 0.0.0.0:8081 --join node1:8080
```

### 10.2 Docker支持

```dockerfile
# Dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates
COPY --from=builder /app/target/release/hevi /usr/local/bin/hevi
EXPOSE 8080
CMD ["hevi", "server"]
```

### 10.3 Configuration

**配置文件** (`hevi.toml`):
```toml
[server]
bind = "0.0.0.0:8080"
workers = 4

[storage]
database_url = "sqlite://data/hevi.db"
max_connections = 10

[cluster]
enabled = true
node_id = "node1"
heartbeat_interval = 100

[logging]
level = "info"
format = "json"
```

---

## 11. Development Plan

### 11.1 Milestones

| Milestone | Target | Scope | Exit Criteria |
|-----------|--------|-------|---------------|
| M1: Foundation | Week 1-2 | Workspace setup, CI/CD, core types, storage layer | Build passes, tests run, dev env reproducible |
| M2: Device Management | Week 3-4 | Device discovery, connection, monitoring | Device CRUD + discovery working |
| M3: Task System | Week 5-6 | Task scheduler, agent pool, execution | Tasks can be created and executed |
| M4: Web UI | Week 7-8 | Leptos frontend, dashboard, device/task pages | Web UI functional, responsive |
| M5: Cluster | Week 9-10 | Raft consensus, node management | Multi-node cluster working |
| M6: Polish | Week 11-12 | NFR optimization, docs, testing | All quality gates met |

### 11.2 Task Decomposition & Priority

| Priority | Feature | Crate | Dependencies | Milestone |
|----------|---------|-------|--------------|-----------|
| P0 | Core types & errors | hevi-core | None | M1 |
| P0 | Storage layer | hevi-storage | hevi-core | M1 |
| P0 | Event bus | hevi-core | None | M1 |
| P1 | Device discovery | hevi-device | hevi-core, hevi-storage | M2 |
| P1 | Device connection | hevi-device | hevi-core | M2 |
| P1 | Task definition | hevi-task | hevi-core, hevi-storage | M3 |
| P1 | Task scheduler | hevi-task | hevi-task-def | M3 |
| P1 | Agent pool | hevi-agent | hevi-core | M3 |
| P1 | REST API | hevi-api | hevi-device, hevi-task | M3 |
| P1 | Basic Web UI | hevi-web | hevi-api | M4 |
| P2 | Device topology | hevi-web | hevi-device | M4 |
| P2 | Task flow viz | hevi-web | hevi-task | M4 |
| P2 | Raft node | hevi-cluster | hevi-core, hevi-storage | M5 |
| P2 | Cluster API | hevi-api | hevi-cluster | M5 |
| P2 | gRPC service | hevi-api | hevi-cluster | M5 |
| P3 | CLI tool | hevi-cli | hevi-api | M6 |
| P3 | Dark mode | hevi-web | hevi-web | M6 |
| P3 | Advanced viz | hevi-web | hevi-web | M6 |

### 11.3 Dependency Chain

```mermaid
graph LR
    CORE[hevi-core<br/>P0] --> STORAGE[hevi-storage<br/>P0]
    CORE --> EVENT[EventBus<br/>P0]
    
    STORAGE --> DEVICE[hevi-device<br/>P1]
    EVENT --> DEVICE
    
    DEVICE --> TASK_DEF[TaskDef<br/>P1]
    STORAGE --> TASK_DEF
    
    TASK_DEF --> TASK_SCHED[TaskScheduler<br/>P1]
    EVENT --> TASK_SCHED
    
    TASK_SCHED --> AGENT[hevi-agent<br/>P1]
    DEVICE --> AGENT
    
    DEVICE --> REST[REST API<br/>P1]
    TASK_SCHED --> REST
    
    REST --> WEB[Web UI<br/>P1]
    
    CORE --> RAFT[Raft<br/>P2]
    STORAGE --> RAFT
    
    RAFT --> CLUSTER_API[Cluster API<br/>P2]
    REST --> CLUSTER_API
    
    DEVICE --> TOPO[Topology<br/>P2]
    WEB --> TOPO
    
    TASK_SCHED --> FLOW[TaskFlow<br/>P2]
    WEB --> FLOW
    
    REST --> CLI[CLI<br/>P3]
    WEB --> DARK[DarkMode<br/>P3]
```

### 11.4 Risk & Mitigation

| Risk | Impact | Likelihood | Mitigation |
|------|--------|------------|------------|
| Leptos WASM bundle size | Medium | Medium | Enable wasm-opt, code splitting, lazy loading |
| Raft implementation complexity | High | Medium | Use mature openraft, extensive testing, chaos engineering |
| SQLite concurrency bottleneck | Medium | Medium | Connection pooling, WAL mode, read replicas |
| Device protocol diversity | High | Medium | Abstract device interface, pluggable drivers |
| WebSocket connection limits | Medium | Low | Horizontal scaling, connection pooling, fallback to polling |
| WASM browser compatibility | Low | Low | Test on target browsers, polyfills if needed |

---

## 12. Open Questions / Risks

### 12.1 Open Questions

1. **MVP Scope**: Should cluster mode be in MVP or Phase 2?
   - Recommendation: Include basic Raft in MVP for architecture validation

2. **Device Protocol**: Should we support non-OpenFang devices?
   - Recommendation: Start with OpenFang only, abstract interface for future extension

3. **Authentication**: Is LDAP/AD integration required in MVP?
   - Recommendation: JWT + API Key for MVP, LDAP in Phase 2

4. **Mobile Support**: Should we optimize for mobile browsers?
   - Recommendation: Responsive design for tablet, mobile app in Phase 2

### 12.2 Technical Risks

| Risk | Status | Mitigation |
|------|--------|------------|
| openraft API stability | Monitoring | Pin to stable version, wrap in internal API |
| Leptos ecosystem maturity | Monitoring | Contribute fixes, maintain forks if needed |
| WASM debugging experience | Accepted | Use wasm-pack, browser devtools, logging |
| SQLite to PostgreSQL migration | Planned | Abstract storage trait from start |

---

## 13. Change History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | 2025-03-16 | System | Initial design document |

---

**Document End**

*This design document follows the hevi project SRS and UCD specifications.*
