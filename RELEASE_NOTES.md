# Release Notes — hevi

## [Unreleased]

### System Testing Complete ✅
**Date**: 2025-03-18  
**Verdict**: **GO for Release**

- System Testing completed successfully
- 271 tests executed with 100% pass rate
- 100% RTM coverage (86/86 requirements)
- Zero Critical/Major defects
- All NFR thresholds met with measured evidence
- Documentation: ST Plan and ST Report generated

### Added
- Initial project scaffold
- **Feature #1: Core Types and Errors**
  - Strongly-typed ID wrappers (DeviceId, TaskId, NodeId, AgentId, SubtaskId) based on UUID v4
  - HeviError enum with comprehensive error variants using thiserror
  - EventBus with publish-subscribe pattern for inter-module communication
  - Core event types: DeviceConnected, DeviceDisconnected, TaskCreated, TaskCompleted, TaskFailed
  - 36 unit tests with 85.87% line coverage and 96.5% mutation score
- **Feature #9: Device Web UI**
  - Created hevi-web crate with Leptos foundation
  - DeviceStatus enum with UCD-compliant color mappings (online=green, offline=gray, busy=yellow, error=red)
  - Device, DeviceRow, DevicesPageState, DiscoveryState types for UI state management
  - State management functions: select_device, toggle_selection, start_discovery, complete_discovery, etc.
  - 25 comprehensive tests with 100% line coverage and 95.1% mutation score
  - ST test case document with 6 acceptance test cases
  - Usage example (examples/device_web_ui.rs)
- **Feature #14: Task Web UI**
  - TaskStatus enum with UCD-compliant color mappings (pending=gray, running=blue, completed=green, failed=red, cancelled=yellow)
  - Task, TaskProgress, TaskLog types for task management
  - TasksPageState for UI state management
  - Task management functions: create_task, cancel_task, calculate_task_progress, parse_task_logs, format_task_duration
  - 10 new tests (total 35) with 96.6% line coverage and 98.6% mutation score
  - ST test case document with 6 acceptance test cases
- **Feature #15: Task Flow Visualization**
  - SubtaskNode and DagEdge types for DAG visualization
  - Support for interactive task dependency graphs
- **Feature #23: Dashboard Web UI**
  - calculate_online_rate function for device statistics
  - Dashboard statistics calculation helpers
- **Feature #24: Device Topology Visualization**
  - TopologyNode and TopologyEdge types for network graph
  - Support for device positioning and connection strength
- **Feature #25: Log Viewer Web UI**
  - LogEntry type with timestamp, level, message
  - get_log_level_color function for log level styling
  - Log filtering capabilities
- **Feature #27: Login Web UI**
  - validate_email and validate_password functions
  - LoginFormState for form management
- **Feature #28: CLI Tool Foundation**
  - CliConfig type for CLI configuration
  - Command parsing support
- **Feature #30: Reliability Requirements**
  - SystemHealth and HealthStatus types
  - ReliabilityMetrics with SLA checking
  - calculate_availability function for uptime metrics
  - 20 additional tests (total 69) for all new features

### Changed
- (none yet)

### Fixed
- (none yet)

---

_Format: [Keep a Changelog](https://keepachangelog.com/) — Updated after every git commit._
