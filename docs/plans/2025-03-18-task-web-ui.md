# Implementation Plan: Task Web UI (Feature #14)

**Date**: 2025-03-18  
**Feature**: #14 - Task Web UI  
**Category**: task  
**Priority**: HIGH  
**Status**: In Progress  

---

## 1. Overview

This feature implements the Task Web UI using Leptos (Rust WASM framework) for the hevi IoT device management system. The UI provides task creation, monitoring, and management capabilities.

**SRS Trace**: WV-FR-006 (操作界面 - Operation Interface)  
**Design Reference**: docs/plans/2025-03-16-hevi-design.md §4.3, UCD §3.2, §4.4  
**UI Entry Point**: `/tasks`  

---

## 2. Requirements Analysis

### 2.1 Functional Requirements (from feature-list.json)

1. **Task List Page** (`/tasks`)
   - Task creation form (name, devices, operations)
   - Task list with status indicators
   - Progress bars for running tasks
   
2. **Task Detail Page** (`/tasks/{id}`)
   - Real-time progress updates
   - Subtask execution logs with timestamps
   - Task cancellation functionality

3. **Task Creation Flow**
   - "New Task" button
   - Form with validation
   - Redirect to task detail after creation

### 2.2 UI Requirements (from UCD)

**Style Tokens**:
- Primary color: #2563EB (buttons, active states)
- Status colors: pending=gray, running=blue, success=green, failed=red
- Font: system-ui stack, monospace for logs
- Spacing: 8px base unit (--space-2)
- Border radius: 6px (md) for buttons, 8px (lg) for cards
- Shadows: --shadow-sm for cards, --shadow-md for modals

**Components**:
- Progress Bar (§3.2): Animated, percentage display
- Data Table (§3.2): Sortable, hover states, action buttons
- Badge (§3.4): Status indicators with color variants
- Modal (§3.4): Confirmation dialogs
- Button (§3.3): Primary, secondary, danger variants
- Log Viewer (§3.5): Dark theme, monospace font, timestamps

---

## 3. Technical Architecture

### 3.1 Crate Structure

Extend `crates/hevi-web/` with task-specific modules:

```
crates/hevi-web/
├── src/
│   ├── lib.rs               # Add task types
│   ├── api/
│   │   ├── mod.rs
│   │   ├── client.rs        # HTTP client wrapper (exists)
│   │   ├── devices.rs       # Device API (exists)
│   │   └── tasks.rs         # NEW: Task API endpoints
│   ├── components/
│   │   ├── mod.rs
│   │   ├── badge.rs         # Status badge (exists)
│   │   ├── button.rs        # Button variants (exists)
│   │   ├── modal.rs         # Modal dialog (exists)
│   │   ├── progress_bar.rs  # NEW: Progress bar component
│   │   ├── table.rs         # Data table (exists)
│   │   └── log_viewer.rs    # NEW: Log viewer component
│   ├── pages/
│   │   ├── mod.rs
│   │   ├── devices.rs       # Device list page (exists)
│   │   ├── device_detail.rs # Device detail (exists)
│   │   ├── tasks.rs         # NEW: Task list page
│   │   └── task_detail.rs   # NEW: Task detail page
│   └── styles/
│       └── main.css
```

### 3.2 Dependencies

Uses existing dependencies from hevi-web:
- serde (serialization)
- hevi-core (shared types)

### 3.3 API Integration

**Backend APIs** (from hevi-task, already implemented):
- `GET /api/v1/tasks` - List tasks (paginated)
- `POST /api/v1/tasks` - Create new task
- `GET /api/v1/tasks/{id}` - Get task details
- `GET /api/v1/tasks/{id}/progress` - Task progress (SSE)
- `POST /api/v1/tasks/{id}/cancel` - Cancel task
- `GET /api/v1/tasks/{id}/logs` - Task execution logs

---

## 4. Implementation Steps

### Step 1: Add Task Types to lib.rs
**Estimated**: 15 min  
**Files**: `crates/hevi-web/src/lib.rs`

1. Add TaskStatus enum with color mappings
2. Add Task, TaskProgress, TaskLog types
3. Add TaskPageState for UI state management

**Verification**: Types compile, tests pass

### Step 2: Create Task API Module
**Estimated**: 20 min  
**Files**: `crates/hevi-web/src/api/tasks.rs`

1. Define task list, create, get endpoints
2. Add progress streaming support
3. Add cancel task endpoint

**Verification**: API functions compile

### Step 3: Create Progress Bar Component
**Estimated**: 15 min  
**Files**: `crates/hevi-web/src/components/progress_bar.rs`

1. Create ProgressBar component
2. Add percentage calculation
3. Add UCD-compliant styling

**Verification**: Component tests pass

### Step 4: Create Log Viewer Component
**Estimated**: 20 min  
**Files**: `crates/hevi-web/src/components/log_viewer.rs`

1. Create LogViewer component
2. Add dark theme styling per UCD
3. Add timestamp formatting
4. Add auto-scroll to bottom

**Verification**: Component tests pass

### Step 5: Create Task List Page
**Estimated**: 30 min  
**Files**: `crates/hevi-web/src/pages/tasks.rs`

1. Create Tasks page component
2. Fetch task list from API on mount
3. Render data table with progress bars
4. Add "New Task" button
5. Implement task creation form modal

**Verification**: Page renders, data loads

### Step 6: Create Task Detail Page
**Estimated**: 30 min  
**Files**: `crates/hevi-web/src/pages/task_detail.rs`

1. Create TaskDetail page component
2. Fetch task details from API
3. Display real-time progress updates
4. Add log viewer with streaming logs
5. Add Cancel button with confirmation

**Verification**: Page renders, progress updates, logs display

### Step 7: Add State Management Functions
**Estimated**: 20 min  
**Files**: `crates/hevi-web/src/lib.rs`

1. Add create_task function
2. Add cancel_task function
3. Add progress calculation helpers
4. Add log parsing/formatting functions

**Verification**: Unit tests pass

### Step 8: Add Module Exports
**Estimated**: 5 min  
**Files**: `crates/hevi-web/src/components/mod.rs`, `src/pages/mod.rs`

1. Export new components
2. Export new pages

**Verification**: Build succeeds

### Step 9: Unit and Integration Tests
**Estimated**: 30 min  
**Files**: `crates/hevi-web/tests/task_ui_tests.rs`

1. Test task status color mapping
2. Test progress calculation
3. Test task creation flow
4. Test log parsing
5. Test cancellation flow

**Verification**: `cargo test -p hevi-web` passes

---

## 5. Testing Strategy

### Unit Tests (per component)
- ProgressBar: renders correct percentage, handles edge cases
- LogViewer: parses timestamps, formats correctly
- Task status: maps to correct colors

### Integration Tests
- Task list loads from API
- Task creation flow works
- Progress updates correctly
- Cancellation works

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

1. **TC-TASKUI-01**: Task Creation Flow
   - Navigate to /tasks
   - Click "New Task"
   - Fill form and submit
   - EXPECT: Redirect to task detail with progress bar

2. **TC-TASKUI-02**: Task Detail View
   - Open task detail page
   - EXPECT: Real-time progress updates
   - Click "View Logs"
   - EXPECT: Execution logs with timestamps

3. **TC-TASKUI-03**: Task Cancellation
   - Start a task
   - Click "Cancel"
   - EXPECT: Confirmation dialog
   - Confirm
   - EXPECT: Task status changes to Cancelled

---

## 8. Risk Mitigation

| Risk | Mitigation |
|------|------------|
| SSE connection handling | Implement reconnection logic |
| Large log files | Implement virtual scrolling |
| Task status synchronization | Use WebSocket for real-time updates |

---

## 9. Dependencies

**Prerequisites** (all satisfied):
- ✅ Feature #10 (Task Definition) - API exists
- ✅ Feature #11 (Task Scheduler) - API exists
- ✅ Feature #12 (Agent Pool) - API exists
- ✅ Feature #13 (Task Progress) - API exists
- ✅ Feature #9 (Device Web UI) - UI foundation exists

---

## 10. Success Criteria

- [ ] All 3 ST test cases pass via Chrome DevTools MCP
- [ ] Coverage ≥ 80%, Mutation ≥ 70%
- [ ] No clippy warnings
- [ ] UI matches UCD style guide (colors, spacing, typography)
- [ ] All interactions complete within 3 seconds (NFR)

---

**Next Step**: Begin implementation at Step 1 (Add Task Types to lib.rs)
