use axum::{
    extract::Path,
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateTaskRequest {
    pub name: String,
    pub command: String,
}

#[derive(Serialize)]
pub struct CreateTaskResponse {
    pub id: String,
    pub status: String,
}

pub async fn create_task(
    Json(req): Json<CreateTaskRequest>,
) -> (StatusCode, Json<CreateTaskResponse>) {
    (
        StatusCode::CREATED,
        Json(CreateTaskResponse {
            id: "task-123".to_string(),
            status: "pending".to_string(),
        }),
    )
}

#[derive(Serialize)]
pub struct TaskProgress {
    pub task_id: String,
    pub percentage: u8,
    pub status: String,
}

pub async fn get_progress(
    Path(id): Path<String>,
) -> Json<TaskProgress> {
    Json(TaskProgress {
        task_id: id,
        percentage: 50,
        status: "running".to_string(),
    })
}

pub async fn retry_task(
    Path(id): Path<String>,
) -> Json<CreateTaskResponse> {
    Json(CreateTaskResponse {
        id,
        status: "retrying".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn should_create_task() {
        let req = CreateTaskRequest {
            name: "Test".to_string(),
            command: "echo test".to_string(),
        };
        let (status, _) = create_task(Json(req)).await;
        assert_eq!(status, StatusCode::CREATED);
    }

    #[tokio::test]
    async fn should_get_progress() {
        let progress = get_progress(Path("task-123".to_string())).await;
        assert_eq!(progress.percentage, 50);
    }
}
