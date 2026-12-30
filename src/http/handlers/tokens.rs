use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Json;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
pub struct IssueTokenRequest {
    pub label: String,
}

#[derive(Debug, Deserialize)]
pub struct BootstrapIssueTokenRequest {
    pub bootstrap_key: String,
    pub label: String,
    pub user_email: String,
}

pub async fn issue_token(
    Json(req): Json<IssueTokenRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let _req = req;

    Ok(Json(json!({
        "data": {
            "token": "implementation-pending",
            "token_type": "Bearer",
            "expires_at": null,
        }
    })))
}

pub async fn revoke_token(
    Path(id): Path<u64>,
) -> Result<StatusCode, (StatusCode, Json<serde_json::Value>)> {
    let _id = id;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn bootstrap_issue_token(
    Json(req): Json<BootstrapIssueTokenRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let _req = req;

    Ok(Json(json!({
        "data": {
            "token": "implementation-pending",
            "token_type": "Bearer",
            "expires_at": null,
        }
    })))
}
