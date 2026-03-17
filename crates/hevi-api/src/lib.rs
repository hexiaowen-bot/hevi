use axum::{
    routing::{get, post},
    Router,
};

pub mod routes;

pub use routes::health;

pub fn create_router() -> Router {
    Router::new()
        .route("/health", get(routes::health::handler))
        .route("/api/v1/auth/login", post(routes::auth::login))
        .route("/api/v1/auth/refresh", post(routes::auth::refresh))
        .route("/api/v1/devices", get(routes::devices::list_devices))
        .route("/api/v1/devices/{id}", get(routes::devices::get_device))
        .route("/api/v1/devices/{id}/execute", post(routes::devices::execute_command))
        .route("/api/v1/tasks", post(routes::tasks::create_task))
        .route("/api/v1/tasks/{id}/progress", get(routes::tasks::get_progress))
        .route("/api/v1/tasks/{id}/retry", post(routes::tasks::retry_task))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::extract::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn should_create_router() {
        let app = create_router();
        // Verify router is created
        let _ = app;
    }
}
