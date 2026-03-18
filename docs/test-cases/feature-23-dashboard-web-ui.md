# System Test Cases: Feature #23 - Dashboard Web UI

**Document ID**: ST-TC-023  
**Feature**: #23 - Dashboard Web UI  
**Category**: web  
**Priority**: HIGH  
**Status**: Ready for Test  
**Date**: 2025-03-18  
**Format**: ISO/IEC/IEEE 29119  

---

## 1. Test Overview

This document contains acceptance test cases for Feature #23: Dashboard Web UI. These tests verify the main dashboard with statistics, charts, and system overview.

**Prerequisites**:
- Backend API running (Features #9, #14, #16)
- Chrome DevTools MCP available
- At least one device and one task in database

---

## 2. Test Cases

### TC-DASH-01: Statistics Cards Display

**Objective**: Verify dashboard shows 4 statistic cards with correct data

**Preconditions**:
- Server running at http://localhost:8080
- User authenticated and on /dashboard
- Database has devices and tasks

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Navigate to /dashboard | Dashboard loads without console errors |
| 2 | Verify statistic cards | 4 cards visible: device count, task count, online rate, success rate |
| 3 | Check card values | Values match actual database counts |
| 4 | Verify card styling | Cards use UCD shadow-md and radius-lg tokens |

**Expected Results**:
- 4 statistic cards displayed in grid layout
- Values are accurate and formatted
- Cards have consistent styling per UCD

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-DASH-02: Charts Display

**Objective**: Verify pie chart and line chart render correctly

**Preconditions**:
- On dashboard page
- Historical task data exists

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Verify pie chart | Pie chart shows device status distribution |
| 2 | Check pie segments | Segments colored: online=green, offline=gray, busy=yellow |
| 3 | Verify line chart | Line chart shows task completion trend over 7 days |
| 4 | Check chart legend | Legend visible and interactive |

**Expected Results**:
- Charts render without errors
- Data points accurate
- Colors match UCD status tokens

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-DASH-03: Recent Tasks Navigation

**Objective**: Verify clicking "View All" navigates to filtered task list

**Preconditions**:
- On dashboard page
- Recent tasks card visible

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Click "View All" on Recent Tasks card | Navigates to /tasks |
| 2 | Verify filter applied | URL includes filter parameter for recent tasks |
| 3 | Check task list | Shows recent tasks sorted by date |
| 4 | Verify back navigation | Browser back returns to dashboard |

**Expected Results**:
- Navigation successful
- Filter pre-applied correctly
- Smooth transition animation

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

## 3. Traceability Matrix

| Test Case | Requirement | Verification Step | Test Type | Result |
|-----------|-------------|-------------------|-----------|--------|
| TC-DASH-01 | WV-FR-001 | Statistics cards | Real | PENDING |
| TC-DASH-02 | WV-FR-001 | Charts display | Real | PENDING |
| TC-DASH-03 | WV-FR-001 | Navigation links | Real | PENDING |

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
