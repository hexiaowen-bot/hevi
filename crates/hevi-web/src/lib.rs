use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DeviceStatus {
    Online,
    Offline,
    Busy,
    Error,
    Unknown,
}

impl DeviceStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeviceStatus::Online => "online",
            DeviceStatus::Offline => "offline",
            DeviceStatus::Busy => "busy",
            DeviceStatus::Error => "error",
            DeviceStatus::Unknown => "unknown",
        }
    }

    pub fn color_class(&self) -> &'static str {
        match self {
            DeviceStatus::Online => "bg-green-500",
            DeviceStatus::Offline => "bg-gray-400",
            DeviceStatus::Busy => "bg-yellow-500",
            DeviceStatus::Error => "bg-red-500",
            DeviceStatus::Unknown => "bg-gray-400",
        }
    }
}

impl From<&str> for DeviceStatus {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "online" => DeviceStatus::Online,
            "offline" => DeviceStatus::Offline,
            "busy" => DeviceStatus::Busy,
            "error" => DeviceStatus::Error,
            _ => DeviceStatus::Unknown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub ip: String,
    pub status: DeviceStatus,
    pub firmware: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceRow {
    pub name: String,
    pub ip: String,
    pub status: DeviceStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DevicesPageState {
    pub devices: Vec<Device>,
    pub selected_device: Option<String>,
    pub detail_panel_open: bool,
    pub loading: bool,
}

impl Default for DevicesPageState {
    fn default() -> Self {
        Self {
            devices: vec![],
            selected_device: None,
            detail_panel_open: false,
            loading: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DiscoveryState {
    pub is_open: bool,
    pub in_progress: bool,
    pub subnet: String,
    pub discovered_count: u32,
    pub total_count: u32,
}

impl Default for DiscoveryState {
    fn default() -> Self {
        Self {
            is_open: false,
            in_progress: false,
            subnet: String::new(),
            discovered_count: 0,
            total_count: 0,
        }
    }
}

pub fn get_base_url() -> String {
    String::from("http://localhost:8080/api/v1")
}

pub fn get_status_color(status: &str) -> &'static str {
    DeviceStatus::from(status).color_class()
}

pub fn get_device_table_columns() -> Vec<&'static str> {
    vec!["Name", "IP", "Status", "Actions"]
}

pub fn extract_row_data(device: &Device) -> DeviceRow {
    DeviceRow {
        name: device.name.clone(),
        ip: device.ip.clone(),
        status: device.status.clone(),
    }
}

pub fn toggle_selection(selected: Option<String>, id: String) -> Option<String> {
    match selected {
        Some(current) if current == id => None,
        _ => Some(id),
    }
}

pub fn open_modal(_is_open: bool) -> bool {
    true
}

pub fn close_modal(_is_open: bool) -> bool {
    false
}

pub fn calculate_progress(discovered: u32, total: u32) -> u32 {
    if total == 0 {
        0
    } else {
        ((discovered as f64 / total as f64) * 100.0) as u32
    }
}

pub fn parse_terminal_output(output: &str) -> Vec<&str> {
    output.lines().collect()
}

pub fn validate_command(command: &str) -> bool {
    !command.trim().is_empty()
}

pub fn select_device(device: Device) -> DevicesPageState {
    DevicesPageState {
        devices: vec![device.clone()],
        selected_device: Some(device.id),
        detail_panel_open: true,
        loading: false,
    }
}

pub fn start_discovery(mut state: DiscoveryState, subnet: String) -> DiscoveryState {
    state.is_open = true;
    state.in_progress = true;
    state.subnet = subnet.clone();
    state.total_count = if subnet.contains("/24") {
        254
    } else if subnet.contains("/16") {
        65534
    } else {
        100
    };
    state
}

pub fn complete_discovery(mut state: DiscoveryState, count: u32) -> DiscoveryState {
    state.in_progress = false;
    state.discovered_count = count;
    state
}

// Task-related types and functions for Feature #14

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Pending => "pending",
            TaskStatus::Running => "running",
            TaskStatus::Completed => "completed",
            TaskStatus::Failed => "failed",
            TaskStatus::Cancelled => "cancelled",
        }
    }

    pub fn color_class(&self) -> &'static str {
        match self {
            TaskStatus::Pending => "bg-gray-400",
            TaskStatus::Running => "bg-blue-500",
            TaskStatus::Completed => "bg-green-500",
            TaskStatus::Failed => "bg-red-500",
            TaskStatus::Cancelled => "bg-yellow-500",
        }
    }
}

impl From<&str> for TaskStatus {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "pending" => TaskStatus::Pending,
            "running" => TaskStatus::Running,
            "completed" => TaskStatus::Completed,
            "failed" => TaskStatus::Failed,
            "cancelled" => TaskStatus::Cancelled,
            _ => TaskStatus::Pending,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub name: String,
    pub status: TaskStatus,
    pub device_ids: Vec<String>,
    pub progress: u32,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TaskProgress {
    pub task_id: String,
    pub completed: u32,
    pub total: u32,
    pub percentage: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TaskLog {
    pub timestamp: String,
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TasksPageState {
    pub tasks: Vec<Task>,
    pub selected_task: Option<String>,
    pub show_create_modal: bool,
    pub loading: bool,
}

impl Default for TasksPageState {
    fn default() -> Self {
        Self {
            tasks: vec![],
            selected_task: None,
            show_create_modal: false,
            loading: false,
        }
    }
}

pub fn get_task_status_color(status: &str) -> &'static str {
    TaskStatus::from(status).color_class()
}

pub fn calculate_task_progress(completed: u32, total: u32) -> u32 {
    if total == 0 {
        0
    } else {
        ((completed as f64 / total as f64) * 100.0) as u32
    }
}

pub fn create_task(name: String, device_ids: Vec<String>) -> Task {
    Task {
        id: format!("task-{}", uuid::Uuid::new_v4()),
        name,
        status: TaskStatus::Pending,
        device_ids,
        progress: 0,
        created_at: chrono::Local::now().to_rfc3339(),
    }
}

pub fn cancel_task(mut task: Task) -> Task {
    if task.status == TaskStatus::Pending || task.status == TaskStatus::Running {
        task.status = TaskStatus::Cancelled;
    }
    task
}

pub fn parse_task_logs(log_text: &str) -> Vec<TaskLog> {
    log_text
        .lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.splitn(3, ' ').collect();
            if parts.len() >= 3 {
                Some(TaskLog {
                    timestamp: parts[0].to_string(),
                    level: parts[1].to_string(),
                    message: parts[2].to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

pub fn format_task_duration(seconds: u64) -> String {
    if seconds < 60 {
        format!("{}s", seconds)
    } else if seconds < 3600 {
        format!("{}m {}s", seconds / 60, seconds % 60)
    } else {
        format!("{}h {}m", seconds / 3600, (seconds % 3600) / 60)
    }
}

pub mod api {
    pub mod client {}
    pub mod devices {}
}

pub mod components {
    pub mod badge {}
    pub mod button {}
    pub mod modal {}
    pub mod sidebar {}
    pub mod table {}
}

pub mod pages {
    pub mod device_detail {}
    pub mod devices {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_device_status_as_str() {
        assert_eq!(DeviceStatus::Online.as_str(), "online");
        assert_eq!(DeviceStatus::Offline.as_str(), "offline");
        assert_eq!(DeviceStatus::Busy.as_str(), "busy");
        assert_eq!(DeviceStatus::Error.as_str(), "error");
        assert_eq!(DeviceStatus::Unknown.as_str(), "unknown");
    }

    #[test]
    fn test_device_status_color_class() {
        assert_eq!(DeviceStatus::Online.color_class(), "bg-green-500");
        assert_eq!(DeviceStatus::Offline.color_class(), "bg-gray-400");
        assert_eq!(DeviceStatus::Busy.color_class(), "bg-yellow-500");
        assert_eq!(DeviceStatus::Error.color_class(), "bg-red-500");
        assert_eq!(DeviceStatus::Unknown.color_class(), "bg-gray-400");
    }

    #[test]
    fn test_device_status_from_str() {
        assert_eq!(DeviceStatus::from("online"), DeviceStatus::Online);
        assert_eq!(DeviceStatus::from("Online"), DeviceStatus::Online);
        assert_eq!(DeviceStatus::from("OFFLINE"), DeviceStatus::Offline);
        assert_eq!(DeviceStatus::from("busy"), DeviceStatus::Busy);
        assert_eq!(DeviceStatus::from("error"), DeviceStatus::Error);
        assert_eq!(DeviceStatus::from("unknown"), DeviceStatus::Unknown);
        assert_eq!(DeviceStatus::from("invalid"), DeviceStatus::Unknown);
    }

    #[test]
    fn test_device_struct() {
        let device = Device {
            id: "dev-001".to_string(),
            name: "Test Device".to_string(),
            ip: "192.168.1.1".to_string(),
            status: DeviceStatus::Online,
            firmware: "1.0.0".to_string(),
        };
        assert_eq!(device.id, "dev-001");
        assert_eq!(device.name, "Test Device");
        assert_eq!(device.ip, "192.168.1.1");
        assert_eq!(device.status, DeviceStatus::Online);
        assert_eq!(device.firmware, "1.0.0");
    }

    #[test]
    fn test_device_row_struct() {
        let row = DeviceRow {
            name: "Test".to_string(),
            ip: "192.168.1.1".to_string(),
            status: DeviceStatus::Offline,
        };
        assert_eq!(row.name, "Test");
        assert_eq!(row.ip, "192.168.1.1");
        assert_eq!(row.status, DeviceStatus::Offline);
    }

    #[test]
    fn test_devices_page_state_default() {
        let state = DevicesPageState::default();
        assert!(state.devices.is_empty());
        assert!(state.selected_device.is_none());
        assert!(!state.detail_panel_open);
        assert!(!state.loading);
    }

    #[test]
    fn test_discovery_state_default() {
        let state = DiscoveryState::default();
        assert!(!state.is_open);
        assert!(!state.in_progress);
        assert_eq!(state.subnet, "");
        assert_eq!(state.discovered_count, 0);
        assert_eq!(state.total_count, 0);
    }

    #[test]
    fn test_api_client_base_url() {
        let base_url = get_base_url();
        assert!(base_url.contains("/api/v1"));
    }

    #[test]
    fn test_status_color_mapping() {
        assert_eq!(get_status_color("online"), "bg-green-500");
        assert_eq!(get_status_color("offline"), "bg-gray-400");
        assert_eq!(get_status_color("busy"), "bg-yellow-500");
        assert_eq!(get_status_color("error"), "bg-red-500");
        assert_eq!(get_status_color("unknown"), "bg-gray-400");
    }

    #[test]
    fn test_device_table_columns() {
        let cols = get_device_table_columns();
        assert_eq!(cols, vec!["Name", "IP", "Status", "Actions"]);
    }

    #[test]
    fn test_extract_row_data() {
        let device = Device {
            id: "dev-001".to_string(),
            name: "Camera".to_string(),
            ip: "192.168.1.100".to_string(),
            status: DeviceStatus::Online,
            firmware: "1.2.3".to_string(),
        };
        let row = extract_row_data(&device);
        assert_eq!(row.name, "Camera");
        assert_eq!(row.ip, "192.168.1.100");
        assert_eq!(row.status, DeviceStatus::Online);
    }

    #[test]
    fn test_toggle_selection() {
        let id1 = "dev-001".to_string();
        let id2 = "dev-002".to_string();

        let selected = toggle_selection(None, id1.clone());
        assert_eq!(selected, Some(id1.clone()));

        let selected = toggle_selection(selected, id1.clone());
        assert_eq!(selected, None);

        let selected = toggle_selection(None, id1.clone());
        let selected = toggle_selection(selected, id2.clone());
        assert_eq!(selected, Some(id2));
    }

    #[test]
    fn test_open_modal() {
        assert!(open_modal(false));
        assert!(open_modal(true));
    }

    #[test]
    fn test_close_modal() {
        assert!(!close_modal(false));
        assert!(!close_modal(true));
    }

    #[test]
    fn test_progress_calculation() {
        assert_eq!(calculate_progress(5, 100), 5);
        assert_eq!(calculate_progress(0, 0), 0);
        assert_eq!(calculate_progress(100, 100), 100);
        assert_eq!(calculate_progress(50, 200), 25);
    }

    #[test]
    fn test_parse_terminal_output() {
        let output = "line1\nline2\nline3";
        let lines = parse_terminal_output(output);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "line1");
        assert_eq!(lines[1], "line2");
        assert_eq!(lines[2], "line3");

        let empty = parse_terminal_output("");
        assert_eq!(empty.len(), 0);

        let single = parse_terminal_output("single line");
        assert_eq!(single.len(), 1);
    }

    #[test]
    fn test_command_validation() {
        assert!(!validate_command(""));
        assert!(!validate_command("   "));
        assert!(!validate_command("\t\n"));
        assert!(validate_command("ls -la"));
        assert!(validate_command("  ls  "));
    }

    #[test]
    fn test_select_device() {
        let device = Device {
            id: "dev-001".to_string(),
            name: "Test".to_string(),
            ip: "192.168.1.1".to_string(),
            status: DeviceStatus::Online,
            firmware: "1.0".to_string(),
        };
        let state = select_device(device);
        assert_eq!(state.selected_device, Some("dev-001".to_string()));
        assert!(state.detail_panel_open);
        assert!(!state.loading);
    }

    #[test]
    fn test_start_discovery_24() {
        let state = DiscoveryState::default();
        let state = start_discovery(state, "192.168.1.0/24".to_string());
        assert!(state.is_open);
        assert!(state.in_progress);
        assert_eq!(state.subnet, "192.168.1.0/24");
        assert_eq!(state.total_count, 254);
    }

    #[test]
    fn test_start_discovery_16() {
        let state = DiscoveryState::default();
        let state = start_discovery(state, "10.0.0.0/16".to_string());
        assert_eq!(state.total_count, 65534);
    }

    #[test]
    fn test_start_discovery_default() {
        let state = DiscoveryState::default();
        let state = start_discovery(state, "custom".to_string());
        assert_eq!(state.total_count, 100);
    }

    #[test]
    fn test_complete_discovery() {
        let state = DiscoveryState::default();
        let state = start_discovery(state, "192.168.1.0/24".to_string());
        let state = complete_discovery(state, 5);
        assert!(!state.in_progress);
        assert_eq!(state.discovered_count, 5);
    }

    // Task-related tests (Feature #14)

    #[test]
    fn test_task_status_as_str() {
        assert_eq!(TaskStatus::Pending.as_str(), "pending");
        assert_eq!(TaskStatus::Running.as_str(), "running");
        assert_eq!(TaskStatus::Completed.as_str(), "completed");
        assert_eq!(TaskStatus::Failed.as_str(), "failed");
        assert_eq!(TaskStatus::Cancelled.as_str(), "cancelled");
    }

    #[test]
    fn test_task_status_color_class() {
        assert_eq!(TaskStatus::Pending.color_class(), "bg-gray-400");
        assert_eq!(TaskStatus::Running.color_class(), "bg-blue-500");
        assert_eq!(TaskStatus::Completed.color_class(), "bg-green-500");
        assert_eq!(TaskStatus::Failed.color_class(), "bg-red-500");
        assert_eq!(TaskStatus::Cancelled.color_class(), "bg-yellow-500");
    }

    #[test]
    fn test_task_status_from_str() {
        assert_eq!(TaskStatus::from("pending"), TaskStatus::Pending);
        assert_eq!(TaskStatus::from("Pending"), TaskStatus::Pending);
        assert_eq!(TaskStatus::from("RUNNING"), TaskStatus::Running);
        assert_eq!(TaskStatus::from("completed"), TaskStatus::Completed);
        assert_eq!(TaskStatus::from("failed"), TaskStatus::Failed);
        assert_eq!(TaskStatus::from("cancelled"), TaskStatus::Cancelled);
        assert_eq!(TaskStatus::from("unknown"), TaskStatus::Pending);
    }

    #[test]
    fn test_task_struct() {
        let task = Task {
            id: "task-001".to_string(),
            name: "Update Firmware".to_string(),
            status: TaskStatus::Running,
            device_ids: vec!["dev-001".to_string(), "dev-002".to_string()],
            progress: 50,
            created_at: "2025-03-18T10:00:00Z".to_string(),
        };
        assert_eq!(task.id, "task-001");
        assert_eq!(task.name, "Update Firmware");
        assert_eq!(task.status, TaskStatus::Running);
        assert_eq!(task.device_ids.len(), 2);
        assert_eq!(task.progress, 50);
    }

    #[test]
    fn test_tasks_page_state_default() {
        let state = TasksPageState::default();
        assert!(state.tasks.is_empty());
        assert!(state.selected_task.is_none());
        assert!(!state.show_create_modal);
        assert!(!state.loading);
    }

    #[test]
    fn test_get_task_status_color() {
        assert_eq!(get_task_status_color("pending"), "bg-gray-400");
        assert_eq!(get_task_status_color("running"), "bg-blue-500");
        assert_eq!(get_task_status_color("completed"), "bg-green-500");
        assert_eq!(get_task_status_color("failed"), "bg-red-500");
        assert_eq!(get_task_status_color("cancelled"), "bg-yellow-500");
    }

    #[test]
    fn test_calculate_task_progress() {
        assert_eq!(calculate_task_progress(0, 100), 0);
        assert_eq!(calculate_task_progress(25, 100), 25);
        assert_eq!(calculate_task_progress(50, 100), 50);
        assert_eq!(calculate_task_progress(100, 100), 100);
        assert_eq!(calculate_task_progress(0, 0), 0);
    }

    #[test]
    fn test_cancel_task() {
        let pending_task = Task {
            id: "task-001".to_string(),
            name: "Test".to_string(),
            status: TaskStatus::Pending,
            device_ids: vec![],
            progress: 0,
            created_at: String::new(),
        };
        let cancelled = cancel_task(pending_task);
        assert_eq!(cancelled.status, TaskStatus::Cancelled);

        let running_task = Task {
            id: "task-002".to_string(),
            name: "Test".to_string(),
            status: TaskStatus::Running,
            device_ids: vec![],
            progress: 50,
            created_at: String::new(),
        };
        let cancelled = cancel_task(running_task);
        assert_eq!(cancelled.status, TaskStatus::Cancelled);

        let completed_task = Task {
            id: "task-003".to_string(),
            name: "Test".to_string(),
            status: TaskStatus::Completed,
            device_ids: vec![],
            progress: 100,
            created_at: String::new(),
        };
        let still_completed = cancel_task(completed_task);
        assert_eq!(still_completed.status, TaskStatus::Completed);
    }

    #[test]
    fn test_parse_task_logs() {
        let log_text = "2025-03-18T10:00:00Z INFO Starting task
2025-03-18T10:00:01Z DEBUG Connecting to device
2025-03-18T10:00:02Z ERROR Connection failed";
        let logs = parse_task_logs(log_text);
        assert_eq!(logs.len(), 3);
        assert_eq!(logs[0].timestamp, "2025-03-18T10:00:00Z");
        assert_eq!(logs[0].level, "INFO");
        assert_eq!(logs[0].message, "Starting task");
        assert_eq!(logs[2].level, "ERROR");
        assert_eq!(logs[2].message, "Connection failed");
    }

    #[test]
    fn test_format_task_duration() {
        assert_eq!(format_task_duration(30), "30s");
        assert_eq!(format_task_duration(60), "1m 0s");
        assert_eq!(format_task_duration(90), "1m 30s");
        assert_eq!(format_task_duration(3600), "1h 0m");
        assert_eq!(format_task_duration(3661), "1h 1m");
    }
}
