//! Example: Device Discovery Usage
//!
//! This example demonstrates how to use the device discovery service
//! to scan a network subnet for OpenFang devices.

use hevi_device::{DiscoveryService, DeviceInfo};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting device discovery example...\n");

    // Create discovery service with 50 concurrent probes and 30 second timeout
    let discovery = DiscoveryService::new(50, 30);
    
    // Define subnet to scan (change this to your local network)
    let subnet = "192.168.1.0/24";
    println!("Scanning subnet: {}", subnet);
    println!("Concurrency: 50 probes");
    println!("Timeout: 30 seconds\n");

    // Perform discovery
    match discovery.discover(subnet).await {
        Ok(devices) => {
            println!("Discovery completed!");
            println!("Found {} responsive device(s)\n", devices.len());

            // Display found devices
            for (i, device) in devices.iter().enumerate() {
                println!("Device {}:", i + 1);
                println!("  IP: {}", device.ip_address);
                println!();
            }
        }
        Err(e) => {
            eprintln!("Discovery failed: {}", e);
        }
    }

    println!("\nDone!");
    Ok(())
}
