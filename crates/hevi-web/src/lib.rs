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
}
