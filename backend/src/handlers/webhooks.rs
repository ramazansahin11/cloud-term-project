use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};

use crate::{
    handlers::surveys::build_survey,
    models::{CreateSurveyRequest, Survey},
    state::AppState,
};

pub async fn import_survey(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateSurveyRequest>,
) -> Result<(StatusCode, Json<Survey>), (StatusCode, String)> {
    let provided = headers
        .get("x-webhook-secret")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if provided != state.config.webhook_secret {
        return Err((StatusCode::UNAUTHORIZED, "Geçersiz webhook anahtarı".to_string()));
    }

    let survey = build_survey("lambda-import".to_string(), payload);
    state
        .cosmos
        .create_item(&survey.user_id, &survey)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok((StatusCode::CREATED, Json(survey)))
}
