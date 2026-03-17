//! Basic usage example for hevi-core types

use hevi_core::{DeviceId, TaskId, HeviError, EventBus, DeviceConnected};
use std::sync::Arc;

fn main() {
    // Create unique identifiers
    let device_id = DeviceId::new();
    let task_id = TaskId::new();
    
    println!("Created device ID: {}", device_id);
    println!("Created task ID: {}", task_id);
    
    // Error handling example
    let error = HeviError::not_found("Device", device_id.to_string());
    println!("Error: {}", error);
    
    // Check error type
    if error.is_not_found() {
        println!("This is a not-found error");
    }
}
