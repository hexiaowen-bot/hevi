# System Test Cases: Feature #27 - Login Web UI

**Document ID**: ST-TC-027  
**Feature**: #27 - Login Web UI  
**Category**: auth  
**Priority**: MEDIUM  
**Status**: Ready for Test  
**Date**: 2025-03-18  
**Format**: ISO/IEC/IEEE 29119  

---

## 1. Test Overview

This document contains acceptance test cases for Feature #27: Login Web UI. These tests verify the login page with form validation and error handling.

**Prerequisites**:
- Backend API running (Feature #26)
- Chrome DevTools MCP available
- At least one user account exists

---

## 2. Test Cases

### TC-LOGIN-01: Login Form Display

**Objective**: Verify login page displays all required elements

**Preconditions**:
- Server running at http://localhost:8080
- User navigated to /login
- Not authenticated

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Navigate to /login | Login page loads |
| 2 | Verify email input | Email input field visible and focused |
| 3 | Verify password input | Password input field visible |
| 4 | Verify Sign In button | Button present and styled per UCD |
| 5 | Verify Forgot Password link | Link present below form |

**Expected Results**:
- All form elements visible
- Styling matches UCD tokens
- No console errors

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-LOGIN-02: Invalid Credentials

**Objective**: Verify error message displayed for invalid credentials

**Preconditions**:
- On login page
- Form is empty

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Enter invalid email | Email field accepts input |
| 2 | Enter invalid password | Password field accepts input |
| 3 | Click Sign In button | Error message displayed |
| 4 | Verify error text | Message: 'Invalid username or password' |
| 5 | Check error styling | Error displayed below form in error color |

**Expected Results**:
- Form validates on submit
- Clear error message shown
- Error styling uses UCD error tokens

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

### TC-LOGIN-03: Valid Login

**Objective**: Verify successful login redirects to dashboard

**Preconditions**:
- On login page
- Valid user credentials available

**Test Steps**:

| Step | Action | Expected Result |
|------|--------|-----------------|
| 1 | Enter valid email | Email accepted |
| 2 | Enter valid password | Password accepted |
| 3 | Click Sign In button | Login request sent |
| 4 | Verify redirect | Redirects to /dashboard |
| 5 | Check localStorage | JWT token stored in localStorage |
| 6 | Verify auth header | Subsequent requests include Authorization header |

**Expected Results**:
- Login successful
- Token stored correctly
- Redirect to dashboard

**Actual Results**: PENDING

**Status**: PENDING

**Test Type**: Real

---

## 3. Traceability Matrix

| Test Case | Requirement | Verification Step | Test Type | Result |
|-----------|-------------|-------------------|-----------|--------|
| TC-LOGIN-01 | WV-FR-006 | Form display | Real | PENDING |
| TC-LOGIN-02 | SEC-NFR-002 | Error handling | Real | PENDING |
| TC-LOGIN-03 | AI-FR-005 | Authentication flow | Real | PENDING |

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
