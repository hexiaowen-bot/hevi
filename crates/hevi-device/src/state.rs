use chrono::{DateTime, Utc};
use hevi_core::types::DeviceId;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// Device connection state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceState {
    Online,
    Offline,
    Unknown,
}

impl Default for DeviceState {
    fn default() -> Self {
        DeviceState::Unknown
    }
}

/// Device state information
#[derive(Debug, Clone)]
pub struct DeviceStateInfo {
    pub device_id: DeviceId,
    pub state: DeviceState,
    pub last_seen: DateTime<Utc>,
    pub last_health_check: Option<DateTime<Utc>>,
    pub consecutive_failures: u32,
}

impl DeviceStateInfo {
    pub fn new(device_id: DeviceId) -> Self {
        Self {
            device_id,
            state: DeviceState::Unknown,
            last_seen: Utc::now(),
            last_health_check: None,
            consecutive_failures: 0,
        }
    }

    pub fn mark_online(&mut self) {
        self.state = DeviceState::Online;
        self.last_seen = Utc::now();
        self.consecutive_failures = 0;
        self.last_health_check = Some(Utc::now());
    }

    pub fn mark_offline(&mut self) {
        self.state = DeviceState::Offline;
        self.last_health_check = Some(Utc::now());
    }

    pub fn record_failure(&mut self) {
        self.consecutive_failures += 1;
        self.last_health_check = Some(Utc::now());
        
        if self.consecutive_failures >= 3 {
            self.state = DeviceState::Offline;
        }
    }
}

/// Device state manager
#[derive(Debug)]
pub struct DeviceStateManager {
    devices: Arc<RwLock<HashMap<DeviceId, DeviceStateInfo>>>,
}

impl DeviceStateManager {
    pub fn new() -> Self {
        Self {
            devices: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a device for state tracking
    pub async fn register_device(&self,
        device_id: DeviceId
    ) -> DeviceStateInfo {
        let mut devices = self.devices.write().await;
        
        devices.entry(device_id)
            .or_insert_with(|| {
                info!("Registering device {} for state tracking", device_id);
                DeviceStateInfo::new(device_id)
            })
            .clone()
    }

    /// Record successful health check
    pub async fn health_check_success(&self,
        device_id: DeviceId
    ) -> Option<DeviceStateInfo> {
        let mut devices = self.devices.write().await;
        
        if let Some(info) = devices.get_mut(&device_id) {
            let old_state = info.state;
            info.mark_online();
            
            if old_state == DeviceState::Offline {
                info!(
                    "Device {} transitioned from Offline to Online",
                    device_id
                );
            } else {
                debug!("Device {} health check succeeded", device_id);
            }
            
            Some(info.clone())
        } else {
            warn!("Health check for unregistered device {}", device_id);
            None
        }
    }

    /// Record failed health check
    pub async fn health_check_failure(&self,
        device_id: DeviceId
    ) -> Option<DeviceStateInfo> {
        let mut devices = self.devices.write().await;
        
        if let Some(info) = devices.get_mut(&device_id) {
            let old_state = info.state;
            info.record_failure();
            
            if old_state != DeviceState::Offline && info.state == DeviceState::Offline {
                warn!(
                    "Device {} transitioned to Offline after {} consecutive failures",
                    device_id,
                    info.consecutive_failures
                );
            }
            
            Some(info.clone())
        } else {
            warn!("Health check failure for unregistered device {}", device_id);
            None
        }
    }

    /// Get device state
    pub async fn get_state(&self,
        device_id: DeviceId
    ) -> Option<DeviceStateInfo> {
        let devices = self.devices.read().await;
        devices.get(&device_id).cloned()
    }

    /// Get all devices
    pub async fn get_all_devices(&self
    ) -> Vec<DeviceStateInfo> {
        let devices = self.devices.read().await;
        devices.values().cloned().collect()
    }

    /// Get devices by state
    pub async fn get_devices_by_state(
        &self,
        state: DeviceState
    ) -> Vec<DeviceStateInfo> {
        let devices = self.devices.read().await;
        devices.values()
            .filter(|d| d.state == state)
            .cloned()
            .collect()
    }
}

impl Default for DeviceStateManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn should_register_device() {
        let manager = DeviceStateManager::new();
        let device_id = DeviceId::new();
        
        let info = manager.register_device(device_id).await;
        assert_eq!(info.device_id, device_id);
        assert_eq!(info.state, DeviceState::Unknown);
    }

    #[tokio::test]
    async fn should_transition_to_online() {
        let manager = DeviceStateManager::new();
        let device_id = DeviceId::new();
        
        manager.register_device(device_id).await;
        let info = manager.health_check_success(device_id).await.unwrap();
        
        assert_eq!(info.state, DeviceState::Online);
        assert_eq!(info.consecutive_failures, 0);
    }

    #[tokio::test]
    async fn should_transition_to_offline_after_3_failures() {
        let manager = DeviceStateManager::new();
        let device_id = DeviceId::new();
        
        manager.register_device(device_id).await;
        
        // First 2 failures should keep it Online
        manager.health_check_success(device_id).await;
        manager.health_check_failure(device_id).await;
        manager.health_check_failure(device_id).await;
        
        let info = manager.get_state(device_id).await.unwrap();
        assert_eq!(info.state, DeviceState::Online);
        assert_eq!(info.consecutive_failures, 2);
        
        // Third failure should transition to Offline
        let info = manager.health_check_failure(device_id).await.unwrap();
        assert_eq!(info.state, DeviceState::Offline);
        assert_eq!(info.consecutive_failures, 3);
    }

    #[tokio::test]
    async fn should_transition_back_to_online() {
        let manager = DeviceStateManager::new();
        let device_id = DeviceId::new();
        
        manager.register_device(device_id).await;
        manager.health_check_success(device_id).await;
        
        // Make it offline
        for _ in 0..3 {
            manager.health_check_failure(device_id).await;
        }
        
        let info = manager.get_state(device_id).await.unwrap();
        assert_eq!(info.state, DeviceState::Offline);
        
        // Successful check should bring it back online
        let info = manager.health_check_success(device_id).await.unwrap();
        assert_eq!(info.state, DeviceState::Online);
        assert_eq!(info.consecutive_failures, 0);
    }

    #[tokio::test]
    async fn should_filter_devices_by_state() {
        let manager = DeviceStateManager::new();
        
        let device1 = DeviceId::new();
        let device2 = DeviceId::new();
        let device3 = DeviceId::new();
        
        manager.register_device(device1).await;
        manager.register_device(device2).await;
        manager.register_device(device3).await;
        
        manager.health_check_success(device1).await;
        manager.health_check_success(device2).await;
        
        // Make device3 offline
        for _ in 0..3 {
            manager.health_check_failure(device3).await;
        }
        
        let online = manager.get_devices_by_state(DeviceState::Online).await;
        let offline = manager.get_devices_by_state(DeviceState::Offline).await;
        
        assert_eq!(online.len(), 2);
        assert_eq!(offline.len(), 1);
    }
}
