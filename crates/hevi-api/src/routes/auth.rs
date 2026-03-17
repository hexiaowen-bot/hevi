use axum::{
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
}

pub async fn login(
    Json(req): Json<LoginRequest>,
) -> (StatusCode, Json<LoginResponse>) {
    // Mock implementation
    (
        StatusCode::OK,
        Json(LoginResponse {
            access_token: format!("jwt-token-for-{}", req.username),
            refresh_token: "refresh-token".to_string(),
            expires_in: 86400, // 24 hours
        }),
    )
}

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

pub async fn refresh(
    Json(_req): Json<RefreshRequest>,
) -> (StatusCode, Json<LoginResponse>) {
    (
        StatusCode::OK,
        Json(LoginResponse {
            access_token: "new-access-token".to_string(),
            refresh_token: "new-refresh-token".to_string(),
            expires_in: 86400,
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn should_login() {
        let req = LoginRequest {
            username: "admin".to_string(),
            password: "secret".to_string(),
        };
        let (status, response) = login(Json(req)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(response.expires_in, 86400);
    }

    #[tokio::test]
    async fn should_refresh() {
        let req = RefreshRequest {
            refresh_token: "old-token".to_string(),
        };
        let (status, _) = refresh(Json(req)).await;
        assert_eq!(status, StatusCode::OK);
    }
}
