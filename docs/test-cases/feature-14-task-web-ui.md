# System Test Cases: Feature #14 - Task Web UI

**Document ID**: ST-TC-014  
**Feature**: #14 - Task Web UI  
**Category**: task  
**Priority**: HIGH  
**Status**: Ready for Test  
**Date**: 2025-03-18  
**Format**: ISO/IEC/IEEE 29119  

---

## 1. Test Overview

This document contains acceptance test cases for Feature #14: Task Web UI. These tests verify the Web UI functionality for task management including task creation, monitoring, and cancellation.

**Prerequisites**:
- Backend API running (Features #10, #11, #12, #13)
- Chrome DevTools MCP available
- At least one device in the database

---

## 2. Test Cases

### TC-TASKUI-01: Task Creation Flow

**Objective**: Verify task creation form and submission flow

**Preconditions**:
- Server running at http://localhost:8080
- API endpoint POST /api/v1/tasks accessible
- At least one device exists in the system

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Navigate to /tasks | Page loads without console errors |
| 2 | Click "New Task" button | Task creation modal opens |
| 3 | Enter task name | Name appears in input field |
| 4 | Select devices | Selected devices appear in list |
| 5 | Add operations | Operations added to task |
| 6 | Click "Create" button | Form submits, modal closes |
| 7 | Verify redirect | Page redirects to /tasks/{id} |
| 8 | Check progress bar | Progress bar visible at 0% |

**Expected Results**:
- Task created successfully
- Redirect to task detail page
- Progress bar displays correctly

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

### TC-TASKUI-02: Task Detail View with Progress

**Objective**: Verify task detail page displays real-time progress updates

**Preconditions**:
- At least one task exists in the system
- Task is in "Running" status

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Navigate to /tasks/{id} | Task detail page loads |
| 2 | Verify progress bar | Progress bar shows current percentage |
| 3 | Wait for updates | Progress bar updates automatically |
| 4 | Click "View Logs" button | Log viewer opens |
| 5 | Verify logs display | Execution logs with timestamps visible |
| 6 | Check log format | Monospace font, dark theme |
| 7 | Close log viewer | Returns to task detail |

**Expected Results**:
- Real-time progress updates display correctly
- Logs show timestamp, level, and message
- Dark-themed log viewer per UCD

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

### TC-TASKUI-03: Task Cancellation

**Objective**: Verify task cancellation flow with confirmation

**Preconditions**:
- At least one task in "Running" status
- On task detail page (/tasks/{id})

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Click "Cancel" button | Confirmation dialog appears |
| 2 | Verify dialog text | "Are you sure you want to cancel?" |
| 3 | Click "Confirm" | Dialog closes, cancellation sent |
| 4 | Wait for status update | Task status changes to "Cancelled" |
| 5 | Verify UI update | Status badge shows "Cancelled" (yellow) |
| 6 | Check progress | Progress bar stops updating |

**Expected Results**:
- Confirmation dialog prevents accidental cancellation
- Status updates to "Cancelled"
- Agents stop execution
- UI reflects cancelled state

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

### TC-TASKUI-04: Task Status Colors

**Objective**: Verify task status displays with correct UCD colors

**Preconditions**:
- Tasks with various statuses exist (Pending, Running, Completed, Failed, Cancelled)

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Navigate to /tasks | Task list displays |
| 2 | Check Pending task | Status badge = gray |
| 3 | Check Running task | Status badge = blue |
| 4 | Check Completed task | Status badge = green |
| 5 | Check Failed task | Status badge = red |
| 6 | Check Cancelled task | Status badge = yellow |

**Expected Results**:
- All status colors match UCD specification
- Badges are clearly visible

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

### TC-TASKUI-05: Task List Pagination

**Objective**: Verify task list handles large numbers of tasks

**Preconditions**:
- More than 20 tasks exist in the system

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Navigate to /tasks | Task list displays first 10-20 tasks |
| 2 | Scroll to bottom | Pagination controls visible |
| 3 | Click "Next" page | Next page of tasks loads |
| 4 | Verify loading | Smooth transition, no page reload |
| 5 | Click "Previous" page | Returns to first page |

**Expected Results**:
- Pagination works correctly
- Smooth transitions between pages
- No full page reloads

**Actual Results**: _To be filled during test execution_

**Status**: _To be filled during test execution_

---

### TC-TASKUI-06: Error Handling

**Objective**: Verify UI handles errors gracefully

**Preconditions**:
- API server available

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Disconnect API server | Connection error message displayed |
| 2 | Attempt to create task | Error: "Cannot connect to server" |
| 3 | Reconnect API server | UI recovers automatically |
| 4 | Submit invalid task data | Validation errors displayed |
| 5 | Cancel non-running task | Error: "Task cannot be cancelled" |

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
| TC-TASKUI-01 | | |
| TC-TASKUI-02 | | |
| TC-TASKUI-03 | | |
| TC-TASKUI-04 | | |
| TC-TASKUI-05 | | |
| TC-TASKUI-06 | | |

**Overall Status**: _To be filled after execution_

**Defects Found**: _To be filled if any_

**Sign-off**:
- Tester: _________________ Date: _______
- Reviewer: _______________ Date: _______

---

## 4. References

- **SRS**: docs/plans/2025-03-16-hevi-srs.md WV-FR-006
- **Design**: docs/plans/2025-03-16-hevi-design.md §4.3
- **UCD**: docs/plans/2025-03-16-hevi-ucd.md §3.2, §4.4
- **API**: hevi-task endpoints
- **Feature Spec**: feature-list.json #14

---

*Document generated by long-task-feature-st skill*
