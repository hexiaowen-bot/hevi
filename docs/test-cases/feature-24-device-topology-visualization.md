# System Test Cases: Feature #24 - Device Topology Visualization

**Document ID**: ST-TC-024  
**Feature**: #24 - Device Topology Visualization  
**Category**: web  
**Priority**: MEDIUM  
**Status**: Ready for Test  
**Date**: 2025-03-18  
**Format**: ISO/IEC/IEEE 29119  

---

## 1. Test Overview

This document contains acceptance test cases for Feature #24: Device Topology Visualization. These tests verify the interactive network topology graph showing device connections.

**Prerequisites**:
- Backend API running (Feature #9)
- Chrome DevTools MCP available
- At least 2 devices in database

---

## 2. Test Cases

### TC-TOPO-01: Topology Graph Display

**Objective**: Verify topology canvas renders with device nodes and connections

**Preconditions**:
- Server running at http://localhost:8080
- User navigated to /topology
- Multiple devices exist in database

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Navigate to /topology | Topology canvas loads |
| 2 | Verify device nodes | Nodes positioned by network proximity |
| 3 | Check connection lines | Lines showing device connections visible |
| 4 | Verify node status | Nodes colored by device status (online=green, etc.) |

**Expected Results**:
- Canvas renders with force-directed or proximity layout
- All devices appear as nodes
- Connection lines visible

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-TOPO-02: Node Interaction

**Objective**: Verify clicking on node shows device details

**Preconditions**:
- On topology page
- At least one device node visible

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Click on device node | Node highlights (glow or border) |
| 2 | Verify side panel | Side panel opens with device details |
| 3 | Check quick actions | Quick action buttons visible (connect, execute, etc.) |
| 4 | Close panel | Panel closes, node deselects |

**Expected Results**:
- Node selection has visual feedback
- Details panel shows correct device info
- Actions are functional

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-TOPO-03: Canvas Controls

**Objective**: Verify zoom, pan, and navigation controls

**Preconditions**:
- On topology page with graph rendered

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Use zoom controls | Smooth zoom in/out with controls |
| 2 | Drag canvas | View pans in drag direction |
| 3 | Double-click node | Navigates to device detail page |
| 4 | Verify reset view | Reset view button returns to default zoom |

**Expected Results**:
- Zoom controls functional
- Panning smooth (60fps)
- Double-click navigation works
- Reset view functional

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

## 3. Traceability Matrix

| Test Case | Requirement | Verification Step | Test Type | Result |
|-----------|-------------|-------------------|-----------|--------|
| TC-TOPO-01 | WV-FR-003 | Topology display | Real | PENDING |
| TC-TOPO-02 | WV-FR-003 | Node interaction | Real | PENDING |
| TC-TOPO-03 | WV-FR-003 | Canvas controls | Real | PENDING |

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
