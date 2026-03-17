# Release Notes — hevi

## [Unreleased]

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

### Changed
- (none yet)

### Fixed
- (none yet)

---

_Format: [Keep a Changelog](https://keepachangelog.com/) — Updated after every git commit._
