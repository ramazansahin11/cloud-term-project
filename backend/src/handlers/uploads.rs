use axum::{extract::State, http::StatusCode, Json};

use crate::{auth::AuthUser, models::PresignResponse, state::AppState};

pub async fn get_presigned_url(
    State(state): State<AppState>,
    _user: AuthUser,
) -> Result<Json<PresignResponse>, (StatusCode, String)> {
    let (upload_url, key) = state
        .s3
        .generate_upload_url()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(PresignResponse { upload_url, key }))
}
