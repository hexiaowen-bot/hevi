# Implementation Plan: Device Web UI (Feature #9)

**Date**: 2025-03-18  
**Feature**: #9 - Device Web UI  
**Category**: device  
**Priority**: HIGH  
**Status**: In Progress  

---

## 1. Overview

This feature implements the Device Web UI using Leptos (Rust WASM framework) for the hevi IoT device management system. The UI provides device list, discovery, and management capabilities.

**SRS Trace**: WV-FR-006 (操作界面 - Operation Interface)  
**Design Reference**: docs/plans/2025-03-16-hevi-design.md §4.5, UCD §3.2, §4.2  
**UI Entry Point**: `/devices`  

---

## 2. Requirements Analysis

### 2.1 Functional Requirements (from feature-list.json)

1. **Device List Page** (`/devices`)
   - Device table with columns: Name, IP, Status, Actions
   - Status indicators (online/offline/busy/error)
   - Row click → device details panel with tabs (Overview, Tasks, Logs)
   
2. **Device Discovery**
   - "Discover Devices" button
   - Discovery progress modal with real-time updates
   - New devices appear in table after discovery
   
3. **Command Execution**
   - "Execute Command" button for Online devices
   - Terminal-like output view for command results
   - Command input with validation

### 2.2 UI Requirements (from UCD)

**Style Tokens**:
- Primary color: #2563EB (buttons, active states)
- Status colors: online=#22C55E, offline=#9CA3AF, busy=#F59E0B, error=#EF4444
- Font: system-ui stack, monospace for terminal
- Spacing: 8px base unit (--space-2)
- Border radius: 6px (md) for buttons, 8px (lg) for cards
- Shadows: --shadow-sm for cards, --shadow-md for modals

**Components**:
- Data Table (§3.2): Sortable, hover states, action buttons
- Badge (§3.4): Status indicators with color variants
- Modal (§3.4): Discovery progress, command execution
- Button (§3.3): Primary, secondary, icon variants
- Log Viewer (§3.5): Dark theme, monospace font

---

## 3. Technical Architecture

### 3.1 Crate Structure

Create new crate: `crates/hevi-web/`

```
crates/hevi-web/
├── Cargo.toml          # Leptos, wasm-bindgen, serde deps
├── src/
│   ├── lib.rs          # Module exports, app initialization
│   ├── app.rs          # Main App component, routing
│   ├── components/     # Reusable UI components
│   │   ├── mod.rs
│   │   ├── table.rs    # Data table component
│   │   ├── badge.rs    # Status badge component
│   │   ├── modal.rs    # Modal dialog component
│   │   ├── button.rs   # Button variants
│   │   └── sidebar.rs  # Navigation sidebar
│   ├── pages/          # Page-level components
│   │   ├── mod.rs
│   │   ├── devices.rs  # Device list page (main)
│   │   └── device_detail.rs # Device detail panel
│   ├── api/            # API client
│   │   ├── mod.rs
│   │   ├── client.rs   # HTTP client wrapper
│   │   └── devices.rs  # Device API endpoints
│   └── styles/         # CSS/tailwind config
│       └── main.css
└── index.html          # HTML entry point
```

### 3.2 Dependencies

```toml
[dependencies]
leptos = { version = "0.6", features = ["csr"] }
leptos_router = { version = "0.6", features = ["csr"] }
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"
js-sys = "0.3"
web-sys = "0.3"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
hevi-core = { path = "../hevi-core" }

[dev-dependencies]
wasm-bindgen-test = "0.3"
```

### 3.3 API Integration

**Backend APIs** (from hevi-api, already implemented):
- `GET /api/v1/devices` - List devices (paginated)
- `GET /api/v1/devices/{id}` - Get device details
- `POST /api/v1/devices/discover` - Start discovery
- `GET /api/v1/devices/discover/{id}/progress` - Discovery progress
- `POST /api/v1/devices/{id}/execute` - Execute command
- `GET /ws` - WebSocket for real-time updates

---

## 4. Implementation Steps

### Step 1: Bootstrap hevi-web crate
**Estimated**: 15 min  
**Files**: `crates/hevi-web/Cargo.toml`, `crates/hevi-web/index.html`

1. Create crate directory structure
2. Add Cargo.toml with Leptos dependencies
3. Create index.html with WASM loader
4. Add to workspace Cargo.toml

**Verification**: `cargo check -p hevi-web` passes

### Step 2: Core types and API client
**Estimated**: 30 min  
**Files**: `src/api/mod.rs`, `src/api/client.rs`, `src/api/devices.rs`

1. Define Device, DeviceStatus types mirroring hevi-core
2. Create ApiClient struct with fetch wrapper
3. Implement device list, get, discover endpoints
4. Add error handling for network/API errors

**Verification**: Unit tests for API client

### Step 3: UI Components (Atomic)
**Estimated**: 45 min  
**Files**: `src/components/*.rs`

1. **Badge component**: Status badge with color variants
2. **Button component**: Primary, secondary, icon variants
3. **Table component**: Sortable data table with columns config
4. **Modal component**: Overlay dialog with header/content/footer slots

**Verification**: Component unit tests, visual verification

### Step 4: Device List Page
**Estimated**: 60 min  
**Files**: `src/pages/devices.rs`

1. Create Devices page component
2. Fetch device list from API on mount
3. Render data table with columns: Name, IP, Status, Actions
4. Status column uses Badge component with device state
5. Actions column: View, Execute Command buttons
6. "Discover Devices" button triggers discovery modal
7. Subscribe to WebSocket for real-time status updates

**Verification**: Page renders, data loads, interactions work

### Step 5: Device Detail Panel
**Estimated**: 45 min  
**Files**: `src/pages/device_detail.rs`

1. Create slide-in panel component (right side)
2. Tabs: Overview, Tasks, Logs
3. Overview tab: Device info, metadata, status history
4. Tasks tab: Recent task executions for this device
5. Logs tab: Device logs (placeholder for now)

**Verification**: Panel opens/closes, tabs switch, data displays

### Step 6: Discovery Modal
**Estimated**: 30 min  
**Files**: Update `src/pages/devices.rs`

1. Create discovery progress modal
2. Input field for subnet (default: 192.168.1.0/24)
3. Progress bar with discovered device count
4. Real-time updates via polling or WebSocket
5. Close on completion, refresh device list

**Verification**: Discovery starts, progress updates, devices added

### Step 7: Command Execution Modal
**Estimated**: 30 min  
**Files**: `src/components/terminal.rs`, update `src/pages/devices.rs`

1. Create terminal-like output component
2. Command input field with validation
3. Execute API call on submit
4. Display output in terminal view
5. Support for multi-line output with scroll

**Verification**: Command sends, output displays, errors handled

### Step 8: Styling and Layout
**Estimated**: 30 min  
**Files**: `src/styles/main.css`, `src/components/sidebar.rs`, `src/app.rs`

1. Add Tailwind CSS or custom CSS with UCD tokens
2. Create layout: Sidebar (240px) + Main content
3. Apply color scheme, spacing, typography from UCD
4. Responsive adjustments for tablet

**Verification**: Visual match to UCD spec, responsive works

### Step 9: Integration and Routing
**Estimated**: 20 min  
**Files**: `src/app.rs`, `src/lib.rs`

1. Set up Leptos router
2. Route `/devices` → Devices page
3. Mount app to DOM
4. Test full user flows

**Verification**: Navigation works, all routes accessible

### Step 10: Unit and Integration Tests
**Estimated**: 45 min  
**Files**: `tests/*.rs`

1. Test API client error handling
2. Test component rendering with mock data
3. Test user interactions (button clicks, form submit)
4. Test WebSocket message handling

**Verification**: `cargo test -p hevi-web` passes

---

## 5. Testing Strategy

### Unit Tests (per component)
- Badge: renders correct color for each status
- Button: click handler called, disabled state works
- Table: sorting, pagination, row selection
- Modal: open/close, escape key, click outside

### Integration Tests
- Device list loads from API
- WebSocket updates reflect in UI
- Discovery flow: start → progress → complete
- Command execution: send → loading → output

### Coverage Targets
- Line coverage: ≥ 80%
- Branch coverage: ≥ 70%
- Mutation score: ≥ 70%

---

## 6. Quality Gates

1. **Build**: `cargo build -p hevi-web` succeeds
2. **Tests**: `cargo test -p hevi-web` passes
3. **Coverage**: `cargo tarpaulin -p hevi-web --out Stdout` ≥ 80%
4. **Mutation**: `cargo mutants -p hevi-web` ≥ 70%
5. **Clippy**: `cargo clippy -p hevi-web -- -D warnings` clean
6. **Format**: `cargo fmt -p hevi-web -- --check` clean

---

## 7. ST Acceptance Test Cases

Per feature-list.json verification_steps:

1. **TC-DEVUI-01**: Device Table Display
   - Navigate to /devices
   - EXPECT: Table with columns Name, IP, Status, Actions
   - EXPECT: Status badges with correct colors

2. **TC-DEVUI-02**: Device Detail Panel
   - Click device row
   - EXPECT: Panel slides in from right
   - EXPECT: Tabs: Overview, Tasks, Logs

3. **TC-DEVUI-03**: Device Discovery
   - Click "Discover Devices"
   - EXPECT: Modal with subnet input
   - EXPECT: Progress updates during discovery
   - EXPECT: New devices appear in table

4. **TC-DEVUI-04**: Command Execution
   - Select Online device
   - Click "Execute Command"
   - Type command, click Run
   - EXPECT: Terminal output displayed

---

## 8. Risk Mitigation

| Risk | Mitigation |
|------|------------|
| WASM bundle size | Code splitting, lazy loading for detail panel |
| WebSocket reconnection | Implement exponential backoff retry |
| Browser compatibility | Test in Chrome, Firefox, Safari |
| Mobile responsiveness | Follow UCD responsive breakpoints |

---

## 9. Dependencies

**Prerequisites** (all satisfied):
- ✅ Feature #4 (Device Discovery) - API exists
- ✅ Feature #5 (Device Connection) - API exists
- ✅ Feature #6 (Device State Management) - API exists
- ✅ Feature #16 (REST API Foundation) - API exists
- ✅ Feature #19 (WebSocket API) - Real-time updates

---

## 10. Success Criteria

- [ ] All 4 ST test cases pass via Chrome DevTools MCP
- [ ] Coverage ≥ 80%, Mutation ≥ 70%
- [ ] No clippy warnings
- [ ] UI matches UCD style guide (colors, spacing, typography)
- [ ] All interactions complete within 3 seconds (NFR)

---

**Next Step**: Begin implementation at Step 1 (Bootstrap hevi-web crate)
