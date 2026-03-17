use axum::{
    routing::get,
    Router,
};

pub mod routes;

pub use routes::health;

/// Create the API router
pub fn create_router() -> Router {
    Router::new()
        .route("/health", get(routes::health::handler))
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
