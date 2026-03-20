# System Test Cases - Feature #26: Authentication System

**Feature ID**: 26  
**Feature Title**: Authentication System  
**Category**: auth  
**Priority**: medium  
**Date**: 2025-03-20  
**Standard**: ISO/IEC/IEEE 29119-3  
**Related Requirements**: AI-FR-005, SEC-NFR-002, SEC-NFR-004, SEC-NFR-005  
**Dependencies**: [16]

---

## Document Control

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | 2025-03-20 | System | Initial ST case document |

---

## Test Case Summary

| Category | Count | Description |
|----------|-------|-------------|
| FUNC (Functional) | 3 | Happy path and error path testing |
| BNDRY (Boundary) | 2 | Edge cases and limits |
| SEC (Security) | 2 | Token validation and security testing |
| **Total** | **7** | |

---

## Test Case: ST-FUNC-026-001 - Login with Valid Credentials

**Case ID**: ST-FUNC-026-001  
**Category**: FUNC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 1

### Objective
Verify that valid credentials return JWT token with 24h expiration when POST /api/v1/auth/login is called.

### Preconditions
- Authentication system is running
- Test user exists with known credentials (username: testuser, password: TestPass123!)
- API endpoint /api/v1/auth/login is accessible
- JWT secret is configured

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Send POST request to `/api/v1/auth/login` with valid credentials | Request accepted |
| 2 | Verify HTTP status code | Returns 200 OK |
| 3 | Verify response contains access_token field | Token string present |
| 4 | Verify response contains refresh_token field | Refresh token string present |
| 5 | Verify response contains token_type field | Value is "Bearer" |
| 6 | Decode access_token JWT payload | Payload contains user_id, username, exp claims |
| 7 | Verify exp claim is 24 hours from now | Expiration timestamp = current_time + 86400 seconds |
| 8 | Verify token can be used for authenticated requests | Subsequent API calls with token succeed |
| 9 | Check audit log for login event | Login recorded with timestamp and IP |

### Postconditions
- Valid JWT token issued
- Token has correct expiration
- User can access protected resources

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-026-001 | AI-FR-005 | 1 | PENDING |

---

## Test Case: ST-FUNC-026-002 - Expired Token Rejection

**Case ID**: ST-FUNC-026-002  
**Category**: FUNC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 2

### Objective
Verify that expired tokens return 401 with appropriate error message when accessing protected endpoints.

### Preconditions
- Authentication system is running
- Valid user credentials available
- Protected API endpoint exists (e.g., `/api/v1/devices`)
- Ability to create/manipulate token expiration

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Login to obtain valid access token | Token received with 24h expiration |
| 2 | Create token with expired timestamp (for testing) | Expired token generated |
| 3 | Send request to protected endpoint with expired token | Request sent with Authorization: Bearer {expired_token} |
| 4 | Verify HTTP status code | Returns 401 Unauthorized |
| 5 | Verify response body contains error message | Message indicates "token expired" or similar |
| 6 | Verify WWW-Authenticate header present | Header suggests token refresh |
| 7 | Wait for valid token to expire (or use short-lived test token) | Token becomes invalid |
| 8 | Retry request with now-expired token | Returns 401 with expired message |
| 9 | Verify error details include expiration timestamp | Response contains readable expiration info |

### Postconditions
- Expired tokens are properly rejected
- Clear error messages provided
- Security is maintained

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-026-002 | AI-FR-005 | 2 | PENDING |

---

## Test Case: ST-FUNC-026-003 - Token Refresh

**Case ID**: ST-FUNC-026-003  
**Category**: FUNC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: 3

### Objective
Verify that valid refresh token returns new access token when POST /api/v1/auth/refresh is called.

### Preconditions
- Authentication system is running
- User is logged in with valid access_token and refresh_token
- Refresh token is not expired
- `/api/v1/auth/refresh` endpoint is accessible

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Send POST to `/api/v1/auth/refresh` with valid refresh_token | Request accepted |
| 2 | Verify HTTP status code | Returns 200 OK |
| 3 | Verify response contains new access_token | New token string different from old |
| 4 | Verify response contains new refresh_token | New refresh token issued |
| 5 | Decode new access_token | Contains updated exp claim (24h from now) |
| 6 | Verify new token works for API access | Request to protected endpoint succeeds |
| 7 | Verify old access_token still works (grace period) or is revoked | Depends on implementation |
| 8 | Verify old refresh_token is invalidated | Cannot be used again |
| 9 | Test refresh with expired access but valid refresh | New tokens issued successfully |

### Postconditions
- New access token issued
- Old refresh token invalidated
- Session continues seamlessly

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-026-003 | AI-FR-005 | 3 | PENDING |

---

## Test Case: ST-BNDRY-026-004 - Invalid Login Attempts

**Case ID**: ST-BNDRY-026-004  
**Category**: BNDRY  
**Test Type**: Real  
**Priority**: Medium  
**Related Verification Step**: N/A

### Objective
Verify that various invalid login attempts are handled correctly without exposing system information.

### Preconditions
- Authentication system is running
- Valid test user exists
- Rate limiting and account lockout policies are configured

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Send login with empty username | Returns 400 Bad Request |
| 2 | Send login with empty password | Returns 400 Bad Request |
| 3 | Send login with non-existent username | Returns 401 Unauthorized (not 404) |
| 4 | Send login with wrong password for existing user | Returns 401 Unauthorized |
| 5 | Send login with SQL injection attempt in username | Returns 401, no SQL error exposed |
| 6 | Send login with extremely long username (>1000 chars) | Returns 400 or 401, no crash |
| 7 | Send login with null bytes in credentials | Request rejected safely |
| 8 | Verify error messages don't reveal user existence | Same error for non-existent vs wrong password |
| 9 | Check failed login attempts are logged | Audit log shows failed attempts |

### Postconditions
- Invalid attempts are rejected
- No information leakage
- System remains stable

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-BNDRY-026-004 | SEC-NFR-003 | N/A | PENDING |

---

## Test Case: ST-BNDRY-026-005 - Token Boundary Values

**Case ID**: ST-BNDRY-026-005  
**Category**: BNDRY  
**Test Type**: Real  
**Priority**: Medium  
**Related Verification Step**: N/A

### Objective
Verify token handling with boundary values including edge cases for token format and size.

### Preconditions
- Authentication system is running
- Protected endpoints available for testing
- Ability to construct malformed tokens

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Send request with empty Authorization header | Returns 401 Unauthorized |
| 2 | Send request with "Bearer " (no token) | Returns 401 Unauthorized |
| 3 | Send request with malformed JWT (not 3 parts) | Returns 401 with decode error |
| 4 | Send request with invalid base64 in token | Returns 401 with parse error |
| 5 | Send request with valid JWT structure but wrong signature | Returns 401 with signature error |
| 6 | Send request with token missing required claims | Returns 401 with validation error |
| 7 | Send request with token expired 1 second ago | Returns 401 with expired message |
| 8 | Send request with token expiring in 1 second | Request succeeds (just in time) |
| 9 | Send request with very large token (>10KB) | Returns 400 or 401, no crash |

### Postconditions
- Boundary cases handled correctly
- No crashes or unexpected behavior
- Error messages are appropriate

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-BNDRY-026-005 | AI-FR-005 | N/A | PENDING |

---

## Test Case: ST-SEC-026-006 - Token Tampering Detection

**Case ID**: ST-SEC-026-006  
**Category**: SEC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: N/A

### Objective
Verify that tampered or forged tokens are detected and rejected to prevent unauthorized access.

### Preconditions
- Authentication system is running
- Valid JWT token available for modification
- JWT secret is securely stored
- Protected endpoints available

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Obtain valid JWT token | Token structure: header.payload.signature |
| 2 | Modify payload (change user_id to another user) | Payload altered |
| 3 | Send request with modified token (original signature) | Returns 401 with signature verification failed |
| 4 | Attempt to generate fake signature | Cannot create valid signature without secret |
| 5 | Try "none" algorithm attack (alg: "none") | Token rejected, algorithm mismatch |
| 6 | Try algorithm confusion attack (RS256 to HS256) | Token rejected if algorithms restricted |
| 7 | Attempt token replay attack (reuse same token) | First use succeeds, subsequent uses succeed (stateless) or fail if blacklisted |
| 8 | Verify JWT secret is not exposed in error messages | No secret leakage in responses |
| 9 | Check audit log for tampering attempts | Security events logged |

### Postconditions
- Tampered tokens are rejected
- Signature verification enforced
- Security events logged

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-SEC-026-006 | SEC-NFR-005 | N/A | PENDING |

---

## Test Case: ST-SEC-026-007 - Brute Force Protection

**Case ID**: ST-SEC-026-007  
**Category**: SEC  
**Test Type**: Real  
**Priority**: High  
**Related Verification Step**: N/A

### Objective
Verify that authentication system implements protection against brute force attacks including rate limiting and account lockout.

### Preconditions
- Authentication system is running
- Valid test user exists
- Rate limiting is configured (e.g., 5 attempts per minute)
- Account lockout is configured (e.g., 30 minutes after 5 failures)

### Test Steps

| Step | 操作 | 预期结果 |
|------|------|----------|
| 1 | Attempt 5 failed logins with wrong password | Each returns 401 Unauthorized |
| 2 | Attempt 6th failed login | Returns 429 Too Many Requests OR account locked |
| 3 | Verify rate limit headers present | X-RateLimit-* headers in response |
| 4 | Wait for rate limit window to reset | Time passes (e.g., 1 minute) |
| 5 | Attempt login with correct password | Login succeeds OR account still locked |
| 6 | If locked, wait for lockout duration | Time passes (e.g., 30 minutes) |
| 7 | Attempt login with correct password after lockout | Login succeeds |
| 8 | Verify lockout events are logged | Security audit shows lockout event |
| 9 | Verify admin can manually unlock account | Administrative unlock works |

### Postconditions
- Rate limiting enforced
- Account lockout works
- Legitimate users can recover access

### Traceability
| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-SEC-026-007 | SEC-NFR-002 | N/A | PENDING |

---

## Traceability Matrix

| Case ID | Requirement | verification_step | Result |
|---------|-------------|-------------------|--------|
| ST-FUNC-026-001 | AI-FR-005 | 1 | PENDING |
| ST-FUNC-026-002 | AI-FR-005 | 2 | PENDING |
| ST-FUNC-026-003 | AI-FR-005 | 3 | PENDING |
| ST-BNDRY-026-004 | SEC-NFR-003 | N/A | PENDING |
| ST-BNDRY-026-005 | AI-FR-005 | N/A | PENDING |
| ST-SEC-026-006 | SEC-NFR-005 | N/A | PENDING |
| ST-SEC-026-007 | SEC-NFR-002 | N/A | PENDING |

---

## Real Test Case Execution Summary

| Case ID | Title | Category | Status | Executed By | Date | Result |
|---------|-------|----------|--------|-------------|------|--------|
| ST-FUNC-026-001 | Login with Valid Credentials | FUNC | NOT_EXECUTED | - | - | PENDING |
| ST-FUNC-026-002 | Expired Token Rejection | FUNC | NOT_EXECUTED | - | - | PENDING |
| ST-FUNC-026-003 | Token Refresh | FUNC | NOT_EXECUTED | - | - | PENDING |
| ST-BNDRY-026-004 | Invalid Login Attempts | BNDRY | NOT_EXECUTED | - | - | PENDING |
| ST-BNDRY-026-005 | Token Boundary Values | BNDRY | NOT_EXECUTED | - | - | PENDING |
| ST-SEC-026-006 | Token Tampering Detection | SEC | NOT_EXECUTED | - | - | PENDING |
| ST-SEC-026-007 | Brute Force Protection | SEC | NOT_EXECUTED | - | - | PENDING |

---

## Sign-off

| Role | Name | Date | Signature |
|------|------|------|-----------|
| Test Engineer | - | - | - |
| Developer | - | - | - |
| QA Lead | - | - | - |

---

**Document Control**:  
**Version**: 1.0  
**Template**: ISO/IEC/IEEE 29119-3  
**Next Review**: Upon feature modification or requirement change
