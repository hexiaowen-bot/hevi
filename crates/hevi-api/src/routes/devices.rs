use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize)]
pub struct DeviceListResponse {
    pub devices: Vec<DeviceInfo>,
    pub total: usize,
}

#[derive(Serialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub ip_address: String,
    pub status: String,
}

#[derive(Deserialize)]
pub struct ListDevicesQuery {
    pub page: Option<usize>,
    pub per_page: Option<usize>,
}

pub async fn list_devices(
    Query(params): Query<ListDevicesQuery>,
) -> (StatusCode, Json<DeviceListResponse>) {
    // Mock implementation
    let devices = vec![
        DeviceInfo {
            id: "1".to_string(),
            name: "Device 1".to_string(),
            ip_address: "192.168.1.1".to_string(),
            status: "online".to_string(),
        },
    ];
    
    (
        StatusCode::OK,
        Json(DeviceListResponse {
            total: devices.len(),
            devices,
        }),
    )
}

pub async fn get_device(
    Path(id): Path<String>,
) -> Result<Json<DeviceInfo>, StatusCode> {
    // Mock implementation
    Ok(Json(DeviceInfo {
        id,
        name: "Device 1".to_string(),
        ip_address: "192.168.1.1".to_string(),
        status: "online".to_string(),
    }))
}

#[derive(Deserialize)]
pub struct ExecuteCommandRequest {
    pub command: String,
}

#[derive(Serialize)]
pub struct ExecuteCommandResponse {
    pub output: String,
    pub exit_code: i32,
}

pub async fn execute_command(
    Path(id): Path<String>,
    Json(req): Json<ExecuteCommandRequest>,
) -> Json<ExecuteCommandResponse> {
    Json(ExecuteCommandResponse {
        output: format!("Executed on {}: {}", id, req.command),
        exit_code: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn should_list_devices() {
        let query = ListDevicesQuery { page: None, per_page: None };
        let (status, _) = list_devices(Query(query)).await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn should_get_device() {
        let result = get_device(Path("1".to_string())).await;
        assert!(result.is_ok());
    }
}
