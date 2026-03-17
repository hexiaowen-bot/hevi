# System Test Cases: Feature #9 - Device Web UI

**Document ID**: ST-TC-009  
**Feature**: #9 - Device Web UI  
**Category**: device  
**Priority**: HIGH  
**Status**: Ready for Test  
**Date**: 2025-03-18  
**Format**: ISO/IEC/IEEE 29119  

---

## 1. Test Overview

This document contains acceptance test cases for Feature #9: Device Web UI. These tests verify the Web UI functionality for device management including device list display, discovery, and command execution.

**Prerequisites**:
- Backend API running (Features #4, #5, #6, #16, #19)
- Chrome DevTools MCP available
- At least one device in the database (for full testing)

---

## 2. Test Cases

### TC-DEVUI-01: Device Table Display

**Objective**: Verify device list page displays correctly with all required columns

**Preconditions**:
- Server running at http://localhost:8080
- API endpoint GET /api/v1/devices accessible

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Navigate to /devices | Page loads without console errors |
| 2 | Verify table columns | Columns present: Name, IP, Status, Actions |
| 3 | Check status badges | Status colors correct: online=green, offline=gray |
| 4 | Verify row interactivity | Rows are clickable for selection |

**Expected Results**:
- Table displays with 4 columns
- Status badges use correct UCD color tokens
- No JavaScript console errors

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

### TC-DEVUI-02: Device Detail Panel

**Objective**: Verify device details panel opens and displays tabs correctly

**Preconditions**:
- At least one device exists in the system
- On device list page (/devices)

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Click on device row | Detail panel slides in from right |
| 2 | Verify panel tabs | Tabs present: Overview, Tasks, Logs |
| 3 | Click Overview tab | Device info and metadata displayed |
| 4 | Click Tasks tab | Recent task list displayed |
| 5 | Click Logs tab | Log viewer placeholder displayed |
| 6 | Click outside panel or X button | Panel closes |

**Expected Results**:
- Panel animation smooth (slides in from right)
- All 3 tabs switch correctly
- Device data loads from API

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

### TC-DEVUI-03: Device Discovery Flow

**Objective**: Verify device discovery modal and progress updates

**Preconditions**:
- User has admin privileges
- Network subnet available for scanning (e.g., 192.168.1.0/24)

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Click "Discover Devices" button | Discovery modal opens |
| 2 | Verify subnet input | Input field pre-filled with default subnet |
| 3 | Enter subnet 192.168.1.0/24 | Subnet accepted |
| 4 | Click Start Discovery | Modal shows progress bar, starts scanning |
| 5 | Wait for discovery | Progress updates in real-time |
| 6 | Discovery completes | Modal shows results, new devices in table |
| 7 | Close modal | Returns to device list with new devices |

**Expected Results**:
- Modal opens/closes correctly
- Progress bar updates during scan
- New devices appear in table with status indicators
- Discovery completes within 30 seconds (per SRS)

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

### TC-DEVUI-04: Command Execution

**Objective**: Verify command execution modal and terminal output

**Preconditions**:
- At least one device with "online" status
- Device supports SSH command execution

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Select device with Online status | Device row highlighted |
| 2 | Click "Execute Command" button | Command modal opens |
| 3 | Type command: ls /tmp | Command appears in input field |
| 4 | Click Run button | Terminal view shows loading spinner |
| 5 | Wait for response | Command output displayed in terminal |
| 6 | Verify output format | Monospace font, proper line breaks |
| 7 | Run second command: uptime | New output replaces or appends |
| 8 | Close modal | Returns to device list |

**Expected Results**:
- Only Online devices show "Execute Command" option
- Terminal uses UCD style (monospace font, dark theme)
- Command executes within 10 seconds (per SRS)
- Output displays correctly with line breaks

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

### TC-DEVUI-05: UI Responsiveness

**Objective**: Verify UI responds correctly to window resize

**Preconditions**:
- Browser window at 1280x720 or larger

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Resize to 1024x768 | Layout adjusts, sidebar may collapse |
| 2 | Resize to 1920x1080 | Full layout with all elements visible |
| 3 | Test table on small width | Table becomes horizontally scrollable |
| 4 | Test on tablet (768px) | Sidebar collapses to icon mode |

**Expected Results**:
- No horizontal scroll on desktop (>1024px)
- Sidebar adapts at <1024px (per UCD)
- Table remains usable at all sizes

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

### TC-DEVUI-06: Error Handling

**Objective**: Verify UI handles errors gracefully

**Preconditions**:
- API server available

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Disconnect API server | Connection error message displayed |
| 2 | Reconnect API server | UI recovers automatically |
| 3 | Attempt discovery on invalid subnet | Validation error shown |
| 4 | Execute command on offline device | Error: "Device is offline" |
| 5 | Enter invalid command | Error message in terminal |

**Expected Results**:
- Clear error messages without console spam
- UI recovers from transient errors
- Form validation prevents invalid input

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

## 3. Test Execution Summary

| Test Case | Status | Notes |
|-----------|--------|-------|
| TC-DEVUI-01 | | |
| TC-DEVUI-02 | | |
| TC-DEVUI-03 | | |
| TC-DEVUI-04 | | |
| TC-DEVUI-05 | | |
| TC-DEVUI-06 | | |

**Overall Status**: _To be filled after execution_

**Defects Found**: _To be filled if any_

**Sign-off**:
- Tester: _________________ Date: _______
- Reviewer: _______________ Date: _______

---

## 4. References

- **SRS**: docs/plans/2025-03-16-hevi-srs.md WV-FR-006
- **Design**: docs/plans/2025-03-16-hevi-design.md §4.5
- **UCD**: docs/plans/2025-03-16-hevi-ucd.md §3.2, §4.2
- **API**: hevi-api device endpoints
- **Feature Spec**: feature-list.json #9

---

*Document generated by long-task-feature-st skill*
