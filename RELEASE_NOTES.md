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

### Changed
- (none yet)

### Fixed
- (none yet)

---

_Format: [Keep a Changelog](https://keepachangelog.com/) — Updated after every git commit._
