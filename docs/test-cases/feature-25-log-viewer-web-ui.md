# System Test Cases: Feature #25 - Log Viewer Web UI

**Document ID**: ST-TC-025  
**Feature**: #25 - Log Viewer Web UI  
**Category**: web  
**Priority**: MEDIUM  
**Status**: Ready for Test  
**Date**: 2025-03-18  
**Format**: ISO/IEC/IEEE 29119  

---

## 1. Test Overview

This document contains acceptance test cases for Feature #25: Log Viewer Web UI. These tests verify real-time log streaming with filtering and search capabilities.

**Prerequisites**:
- Backend API running (Feature #9, #19)
- Chrome DevTools MCP available
- Log data exists in system

---

## 2. Test Cases

### TC-LOG-01: Log Viewer Display

**Objective**: Verify log viewer renders with correct columns and styling

**Preconditions**:
- Server running at http://localhost:8080
- User navigated to /logs
- Log data exists

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Navigate to /logs | Log viewer loads with dark theme |
| 2 | Verify columns | Columns: timestamp, level badge, message |
| 3 | Check auto-scroll | View auto-scrolls to bottom on new logs |
| 4 | Verify level colors | ERROR=red, WARN=yellow, INFO=blue, DEBUG=gray |

**Expected Results**:
- Dark-themed log viewer per UCD
- Timestamp and level badges visible
- Auto-scroll functional

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-LOG-02: Log Filtering

**Objective**: Verify log filtering by level works correctly

**Preconditions**:
- On log viewer page
- Mixed log levels exist

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Type 'ERROR' in filter | Only ERROR and above logs displayed |
| 2 | Verify count | Count shows 'Showing X of Y' format |
| 3 | Clear filter | All logs displayed again |
| 4 | Filter by different level | Correct level logs shown |

**Expected Results**:
- Filter updates log list in real-time
- Count updates correctly
- Clear filter restores full view

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-LOG-03: Log Entry Details

**Objective**: Verify expanding log entry shows full details

**Preconditions**:
- On log viewer page
- Log entries visible

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Click on log entry | Entry expands showing full JSON payload |
| 2 | Verify full message | Complete log message visible |
| 3 | Click 'Copy' button | Full log line copied to clipboard |
| 4 | Verify clipboard | Clipboard contains correct log text |

**Expected Results**:
- Expansion animation smooth
- Full JSON payload visible
- Copy button functional

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

## 3. Traceability Matrix

| Test Case | Requirement | Verification Step | Test Type | Result |
|-----------|-------------|-------------------|-----------|--------|
| TC-LOG-01 | WV-FR-004 | Log display | Real | PENDING |
| TC-LOG-02 | WV-FR-004 | Log filtering | Real | PENDING |
| TC-LOG-03 | WV-FR-004 | Log details | Real | PENDING |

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
