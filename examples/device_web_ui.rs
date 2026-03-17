//! Example: Device Web UI Usage
//!
//! This example demonstrates how to use the hevi-web types and state management
//! for the Device Web UI (Feature #9).

use hevi_web::{
    calculate_progress, complete_discovery, extract_row_data, get_device_table_columns,
    get_status_color, select_device, start_discovery, toggle_selection, validate_command, Device,
    DeviceRow, DeviceStatus, DevicesPageState, DiscoveryState,
};

fn main() {
    println!("=== Device Web UI Example ===\n");

    // Example 1: Create devices with different statuses
    println!("1. Creating devices:");
    let devices = vec![
        Device {
            id: "dev-001".to_string(),
            name: "Living Room Camera".to_string(),
            ip: "192.168.1.101".to_string(),
            status: DeviceStatus::Online,
            firmware: "2.1.0".to_string(),
        },
        Device {
            id: "dev-002".to_string(),
            name: "Front Door Sensor".to_string(),
            ip: "192.168.1.102".to_string(),
            status: DeviceStatus::Offline,
            firmware: "1.5.2".to_string(),
        },
        Device {
            id: "dev-003".to_string(),
            name: "Garage Controller".to_string(),
            ip: "192.168.1.103".to_string(),
            status: DeviceStatus::Busy,
            firmware: "3.0.1".to_string(),
        },
    ];

    for device in &devices {
        let color = device.status.color_class();
        println!(
            "   {} - {} ({}) - {}",
            device.name,
            device.ip,
            device.status.as_str(),
            color
        );
    }

    // Example 2: Get table columns
    println!("\n2. Device table columns:");
    let columns = get_device_table_columns();
    println!("   {:?}", columns);

    // Example 3: Extract row data
    println!("\n3. Extracting row data for table:");
    for device in &devices {
        let row = extract_row_data(device);
        println!("   {} | {} | {:?}", row.name, row.ip, row.status);
    }

    // Example 4: Status color mapping
    println!("\n4. Status color mapping:");
    let statuses = vec!["online", "offline", "busy", "error", "unknown"];
    for status in statuses {
        let color = get_status_color(status);
        println!("   {} => {}", status, color);
    }

    // Example 5: Device selection flow
    println!("\n5. Device selection flow:");
    let mut page_state = DevicesPageState::default();
    println!("   Initial: selected={:?}", page_state.selected_device);

    page_state = select_device(devices[0].clone());
    println!(
        "   After select: selected={:?}, panel_open={}",
        page_state.selected_device, page_state.detail_panel_open
    );

    // Example 6: Toggle selection
    println!("\n6. Toggle selection:");
    let mut selected: Option<String> = None;
    selected = toggle_selection(selected, "dev-001".to_string());
    println!("   Select dev-001: {:?}", selected);
    selected = toggle_selection(selected, "dev-001".to_string());
    println!("   Toggle again: {:?}", selected);
    selected = toggle_selection(selected, "dev-002".to_string());
    println!("   Select dev-002: {:?}", selected);

    // Example 7: Discovery flow
    println!("\n7. Device discovery flow:");
    let mut discovery = DiscoveryState::default();
    println!(
        "   Initial: open={}, in_progress={}",
        discovery.is_open, discovery.in_progress
    );

    discovery = start_discovery(discovery, "192.168.1.0/24".to_string());
    println!(
        "   Started: open={}, in_progress={}, subnet={}, total={}",
        discovery.is_open, discovery.in_progress, discovery.subnet, discovery.total_count
    );

    // Simulate progress
    for i in [10, 25, 50, 75, 100] {
        discovery.discovered_count = i;
        let progress = calculate_progress(discovery.discovered_count, discovery.total_count);
        println!(
            "   Progress: {}/{} ({}%)",
            i, discovery.total_count, progress
        );
    }

    discovery = complete_discovery(discovery, 100);
    println!(
        "   Completed: in_progress={}, discovered={}",
        discovery.in_progress, discovery.discovered_count
    );

    // Example 8: Command validation
    println!("\n8. Command validation:");
    let commands = vec!["ls -la", "", "   ", "uptime"];
    for cmd in commands {
        let valid = validate_command(cmd);
        println!(
            "   '{}' => {}",
            cmd,
            if valid { "valid" } else { "invalid" }
        );
    }

    println!("\n=== Example Complete ===");
}
