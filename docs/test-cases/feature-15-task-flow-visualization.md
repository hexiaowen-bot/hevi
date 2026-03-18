# System Test Cases: Feature #15 - Task Flow Visualization

**Document ID**: ST-TC-015  
**Feature**: #15 - Task Flow Visualization  
**Category**: task  
**Priority**: MEDIUM  
**Status**: Ready for Test  
**Date**: 2025-03-18  
**Format**: ISO/IEC/IEEE 29119  

---

## 1. Test Overview

This document contains acceptance test cases for Feature #15: Task Flow Visualization. These tests verify the interactive DAG visualization of task dependencies and execution flow.

**Prerequisites**:
- Backend API running (Features #10, #11, #12, #13)
- Chrome DevTools MCP available
- At least one task with dependencies created

---

## 2. Test Cases

### TC-FLOW-01: DAG Graph Display

**Objective**: Verify DAG graph renders correctly with node status colors

**Preconditions**:
- Server running at http://localhost:8080
- Task with dependencies exists in database
- User navigated to /tasks/{id}/flow

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Navigate to task flow page | Flow view loads without errors |
| 2 | Verify DAG nodes | Nodes colored by status: pending=gray, running=blue, success=green, failed=red |
| 3 | Verify node connections | Edges show dependency relationships |
| 4 | Check node labels | Each node displays subtask name and status |

**Expected Results**:
- DAG renders with correct status colors per UCD tokens
- All dependency edges visible
- No JavaScript console errors

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-FLOW-02: Interactive Node Details

**Objective**: Verify clicking on nodes shows details panel

**Preconditions**:
- On task flow view page
- At least one running or completed subtask

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Click on running node | Side panel opens with subtask details |
| 2 | Verify panel content | Device info, execution logs, status shown |
| 3 | Check live logs | Logs update in real-time for running tasks |
| 4 | Close panel | Panel closes, graph still visible |

**Expected Results**:
- Side panel slides in smoothly
- Real-time log updates via WebSocket
- Panel closes without page reload

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-FLOW-03: Canvas Interactions

**Objective**: Verify pan and zoom functionality

**Preconditions**:
- On task flow view page with DAG rendered

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Drag canvas | View pans smoothly in drag direction |
| 2 | Scroll wheel up | Canvas zooms in (nodes get larger) |
| 3 | Scroll wheel down | Canvas zooms out (nodes get smaller) |
| 4 | Double-click node | Navigates to device detail page |

**Expected Results**:
- Pan and zoom are smooth (60fps)
- Node positions scale correctly
- Double-click navigation works

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

## 3. Traceability Matrix

| Test Case | Requirement | Verification Step | Test Type | Result |
|-----------|-------------|-------------------|-----------|--------|
| TC-FLOW-01 | WV-FR-002 | DAG graph display | Real | PENDING |
| TC-FLOW-02 | WV-FR-002 | Node interaction | Real | PENDING |
| TC-FLOW-03 | WV-FR-002 | Canvas controls | Real | PENDING |

---

## 4. Real Test Case Execution Summary

| Metric | Count |
|--------|-------|
| Total Real Cases | 3 |
| Passed | 0 |
| Failed | 0 |
| Pending | 3 |

---

**End of Document**
