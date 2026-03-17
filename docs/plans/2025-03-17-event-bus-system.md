# Feature #3: Event Bus System - Implementation Plan

**Date**: 2025-03-17  
**Feature ID**: 3  
**Category**: core  
**Priority**: high  
**Status**: In Progress  
**Dependencies**: [1] ✓

## Overview

Enhance the EventBus from Feature #1 to support non-blocking event publishing, ensuring slow subscribers don't block fast ones. Add DeviceDiscovered event type.

## Verification Steps (from feature-list.json)

1. **Multi-subscriber delivery**: Given an EventBus instance, when publishing DeviceDiscovered event, then all subscribers should receive the event
2. **Non-blocking**: Given multiple subscribers, when one subscriber is slow, then it should not block other subscribers
3. **Unsubscribe**: Given a subscriber, when unsubscribing, then no further events should be delivered

## Implementation Tasks

### Task 1: Add DeviceDiscovered Event
- [ ] Define `DeviceDiscovered` struct with device info fields
- [ ] Implement `Event` trait for DeviceDiscovered
- [ ] Add test for DeviceDiscovered event type

### Task 2: Implement Non-Blocking Publish
- [ ] Modify `publish` method to spawn tasks for each handler
- [ ] Use `tokio::spawn` for concurrent handler execution
- [ ] Ensure event is cloned for each handler (Arc for efficiency)

### Task 3: Add Non-Blocking Tests
- [ ] Test that slow handler doesn't block fast handler
- [ ] Test concurrent event delivery
- [ ] Test event ordering guarantees (best-effort)

### Task 4: Verify All Existing Tests Pass
- [ ] Run full test suite
- [ ] Ensure no regressions

## Changes to Make

### Modified Files
- `crates/hevi-core/src/events.rs` - Add DeviceDiscovered, make publish non-blocking

### No New Files
This feature enhances existing code in hevi-core.

## Design Decisions

1. **Non-blocking Strategy**: Use `tokio::spawn` to execute handlers concurrently
2. **Error Handling**: Handler errors are logged but don't affect other handlers
3. **Ordering**: Best-effort ordering, no strict guarantee due to concurrency

## Acceptance Criteria

- [ ] All 3 verification steps pass
- [ ] Coverage gates met (line ≥80%, branch ≥70%)
- [ ] Mutation score ≥70%
- [ ] All existing tests still pass (no regressions)
