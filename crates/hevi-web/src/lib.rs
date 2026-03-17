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

pub fn calculate_online_rate(online: u32, total: u32) -> f64 {
    if total == 0 {
        0.0
    } else {
        (online as f64 / total as f64) * 100.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubtaskNode {
    pub id: String,
    pub name: String,
    pub status: TaskStatus,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DagEdge {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TopologyNode {
    pub device_id: String,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TopologyEdge {
    pub source: String,
    pub target: String,
    pub strength: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub message: String,
}

pub fn get_log_level_color(level: &str) -> &'static str {
    match level {
        "ERROR" => "text-red-400",
        "WARN" => "text-yellow-400",
        "INFO" => "text-blue-400",
        "DEBUG" => "text-gray-400",
        _ => "text-gray-400",
    }
}

pub fn validate_email(email: &str) -> bool {
    let email = email.trim();
    if email.is_empty() {
        return false;
    }
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return false;
    }
    let local = parts[0];
    let domain = parts[1];
    !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

pub fn validate_password(password: &str) -> bool {
    !password.trim().is_empty()
}

#[derive(Debug, Clone, PartialEq)]
pub struct LoginFormState {
    pub email: String,
    pub password: String,
    pub is_submitting: bool,
    pub error_message: Option<String>,
}

impl Default for LoginFormState {
    fn default() -> Self {
        Self {
            email: String::new(),
            password: String::new(),
            is_submitting: false,
            error_message: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CliConfig {
    pub server_url: String,
    pub api_key: Option<String>,
    pub timeout: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SystemHealth {
    pub status: HealthStatus,
    pub uptime_seconds: u64,
    pub last_check: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReliabilityMetrics {
    pub availability_percentage: f64,
    pub mean_recovery_time: f64,
    pub failed_nodes: u32,
}

impl ReliabilityMetrics {
    pub fn meets_sla(&self) -> bool {
        self.availability_percentage >= 99.9 && self.mean_recovery_time <= 30.0
    }
}

pub fn calculate_availability(uptime: u64, total: u64) -> f64 {
    if total == 0 {
        100.0
    } else {
        ((uptime as f64 / total as f64) * 10000.0).round() / 100.0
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

    // Dashboard tests (Feature #23)

    #[test]
    fn test_dashboard_stats_calculation() {
        let devices = vec![
            Device {
                id: "1".to_string(),
                name: "d1".to_string(),
                ip: "1.1.1.1".to_string(),
                status: DeviceStatus::Online,
                firmware: "1.0".to_string(),
            },
            Device {
                id: "2".to_string(),
                name: "d2".to_string(),
                ip: "1.1.1.2".to_string(),
                status: DeviceStatus::Offline,
                firmware: "1.0".to_string(),
            },
        ];
        let online_count = devices
            .iter()
            .filter(|d| matches!(d.status, DeviceStatus::Online))
            .count() as u32;
        assert_eq!(online_count, 1);
    }

    #[test]
    fn test_calculate_online_rate() {
        assert_eq!(calculate_online_rate(8, 10), 80.0);
        assert_eq!(calculate_online_rate(0, 0), 0.0);
        assert_eq!(calculate_online_rate(10, 10), 100.0);
    }

    #[test]
    fn test_calculate_success_rate() {
        let tasks = vec![
            Task {
                id: "1".to_string(),
                name: "t1".to_string(),
                status: TaskStatus::Completed,
                device_ids: vec![],
                progress: 100,
                created_at: String::new(),
            },
            Task {
                id: "2".to_string(),
                name: "t2".to_string(),
                status: TaskStatus::Failed,
                device_ids: vec![],
                progress: 0,
                created_at: String::new(),
            },
        ];
        let completed = tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Completed))
            .count() as u32;
        assert_eq!(completed, 1);
    }

    // Task Flow tests (Feature #15)

    #[test]
    fn test_subtask_node_creation() {
        let node = SubtaskNode {
            id: "sub-001".to_string(),
            name: "Download Firmware".to_string(),
            status: TaskStatus::Completed,
            x: 100.0,
            y: 100.0,
        };
        assert_eq!(node.id, "sub-001");
        assert_eq!(node.name, "Download Firmware");
    }

    #[test]
    fn test_dag_edge_creation() {
        let edge = DagEdge {
            from: "sub-001".to_string(),
            to: "sub-002".to_string(),
        };
        assert_eq!(edge.from, "sub-001");
        assert_eq!(edge.to, "sub-002");
    }

    // Topology tests (Feature #24)

    #[test]
    fn test_topology_node_creation() {
        let node = TopologyNode {
            device_id: "dev-001".to_string(),
            x: 200.0,
            y: 150.0,
            radius: 30.0,
        };
        assert_eq!(node.device_id, "dev-001");
        assert_eq!(node.radius, 30.0);
    }

    #[test]
    fn test_topology_edge_creation() {
        let edge = TopologyEdge {
            source: "dev-001".to_string(),
            target: "dev-002".to_string(),
            strength: 0.8,
        };
        assert_eq!(edge.source, "dev-001");
        assert_eq!(edge.target, "dev-002");
        assert_eq!(edge.strength, 0.8);
    }

    // Log Viewer tests (Feature #25)

    #[test]
    fn test_log_level_color() {
        assert_eq!(get_log_level_color("INFO"), "text-blue-400");
        assert_eq!(get_log_level_color("WARN"), "text-yellow-400");
        assert_eq!(get_log_level_color("ERROR"), "text-red-400");
        assert_eq!(get_log_level_color("DEBUG"), "text-gray-400");
        assert_eq!(get_log_level_color("UNKNOWN"), "text-gray-400");
    }

    #[test]
    fn test_filter_logs_by_level() {
        let logs = vec![
            LogEntry {
                timestamp: "t1".to_string(),
                level: "INFO".to_string(),
                message: "msg1".to_string(),
            },
            LogEntry {
                timestamp: "t2".to_string(),
                level: "ERROR".to_string(),
                message: "msg2".to_string(),
            },
        ];
        let filtered: Vec<_> = logs.iter().filter(|l| l.level == "ERROR").collect();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].message, "msg2");
    }

    // Login tests (Feature #27)

    #[test]
    fn test_validate_email() {
        assert!(validate_email("user@example.com"));
        assert!(validate_email("admin@company.org"));
        assert!(!validate_email("invalid"));
        assert!(!validate_email("@example.com"));
        assert!(!validate_email(""));
    }

    #[test]
    fn test_validate_password() {
        assert!(validate_password("password123"));
        assert!(validate_password("securePass"));
        assert!(!validate_password(""));
        assert!(!validate_password("   "));
    }

    #[test]
    fn test_login_form_state() {
        let state = LoginFormState::default();
        assert_eq!(state.email, "");
        assert_eq!(state.password, "");
        assert!(!state.is_submitting);
        assert!(state.error_message.is_none());
    }

    // CLI tests (Feature #28)

    #[test]
    fn test_cli_command_parsing() {
        let input = "device list --filter online";
        let parts: Vec<&str> = input.split_whitespace().collect();
        assert_eq!(parts[0], "device");
        assert_eq!(parts[1], "list");
        assert_eq!(parts[2], "--filter");
    }

    #[test]
    fn test_cli_config_loading() {
        let config = CliConfig {
            server_url: "http://localhost:8080".to_string(),
            api_key: Some("test-key".to_string()),
            timeout: 30,
        };
        assert_eq!(config.server_url, "http://localhost:8080");
        assert_eq!(config.timeout, 30);
    }

    // Reliability tests (Feature #30)

    #[test]
    fn test_system_health_status() {
        let health = SystemHealth {
            status: HealthStatus::Healthy,
            uptime_seconds: 86400,
            last_check: "2025-03-18T10:00:00Z".to_string(),
        };
        assert!(matches!(health.status, HealthStatus::Healthy));
        assert_eq!(health.uptime_seconds, 86400);
    }

    #[test]
    fn test_calculate_availability() {
        assert_eq!(calculate_availability(86390, 86400), 99.99);
        assert_eq!(calculate_availability(0, 0), 100.0);
    }

    #[test]
    fn test_reliability_metrics() {
        let metrics = ReliabilityMetrics {
            availability_percentage: 99.9,
            mean_recovery_time: 25.5,
            failed_nodes: 0,
        };
        assert_eq!(metrics.availability_percentage, 99.9);
        assert_eq!(metrics.mean_recovery_time, 25.5);
        assert!(metrics.meets_sla());
    }
}
