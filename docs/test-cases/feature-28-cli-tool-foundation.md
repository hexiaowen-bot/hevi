# System Test Cases: Feature #28 - CLI Tool Foundation

**Document ID**: ST-TC-028  
**Feature**: #28 - CLI Tool Foundation  
**Category**: cli  
**Priority**: LOW  
**Status**: Ready for Test  
**Date**: 2025-03-18  
**Format**: ISO/IEC/IEEE 29119  

---

## 1. Test Overview

This document contains acceptance test cases for Feature #28: CLI Tool Foundation. These tests verify the command-line interface with subcommands and configuration.

**Prerequisites**:
- CLI binary built: `./target/release/hevi`
- Backend server running (for device list test)

---

## 2. Test Cases

### TC-CLI-01: CLI Version Command

**Objective**: Verify CLI displays version correctly

**Preconditions**:
- CLI binary exists at ./target/release/hevi

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Run `./target/release/hevi --version` | Version number displayed |
| 2 | Verify format | Format: hevi X.Y.Z |
| 3 | Check exit code | Exit code 0 |

**Expected Results**:
- Version displays correctly
- Clean output without errors
- Proper exit code

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-CLI-02: Server Start Command

**Objective**: Verify CLI can start server with config file

**Preconditions**:
- hevi.toml config file exists
- Port 8080 available

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Run `./target/release/hevi server --config hevi.toml` | Server starts |
| 2 | Verify startup message | Message shows bind address |
| 3 | Check health endpoint | curl http://localhost:8080/health returns 200 |
| 4 | Stop server | Server stops cleanly with Ctrl+C |

**Expected Results**:
- Server starts successfully
- Config file loaded
- Health endpoint responsive

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-CLI-03: Device List Command

**Objective**: Verify CLI can list devices

**Preconditions**:
- Server running
- At least one device in database

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Run `./target/release/hevi device list` | Device list displayed |
| 2 | Verify table format | Columns: ID, Name, IP, Status |
| 3 | Check status colors | Status shown with color indicators |
| 4 | Verify data accuracy | Data matches database |

**Expected Results**:
- Table displays correctly
- All devices shown
- Format consistent

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

## 3. Traceability Matrix

| Test Case | Requirement | Verification Step | Test Type | Result |
|-----------|-------------|-------------------|-----------|--------|
| TC-CLI-01 | AI-FR-004 | Version command | Real | PENDING |
| TC-CLI-02 | AI-FR-004 | Server command | Real | PENDING |
| TC-CLI-03 | AI-FR-004 | Device list command | Real | PENDING |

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
