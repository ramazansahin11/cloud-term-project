use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use chrono::Utc;
use serde_json::json;
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    models::{
        CreateSurveyRequest, OptionStat, Question, QuestionResult, QuestionType, Survey,
        SurveyResultsResponse, VoteRecord, VoteRequest,
    },
    state::AppState,
};

fn require_user(headers: &HeaderMap) -> Result<String, (StatusCode, String)> {
    headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or((
            StatusCode::UNAUTHORIZED,
            "Bu işlem için Entra ID ile giriş yapmalısınız.".to_string(),
        ))
}

pub fn build_survey(user_id: String, req: CreateSurveyRequest) -> Survey {
    let questions = req
        .questions
        .into_iter()
        .map(|q| {
            let options = match q.question_type {
                QuestionType::Binary => vec!["Evet".to_string(), "Hayır".to_string()],
                QuestionType::MultipleChoice => q.options.unwrap_or_default(),
            };
            Question {
                id: Uuid::new_v4().to_string(),
                text: q.text,
                question_type: q.question_type,
                options,
            }
        })
        .collect();

    Survey {
        id: Uuid::new_v4().to_string(),
        user_id,
        doc_type: "survey".to_string(),
        title: req.title,
        description: req.description,
        questions,
        created_at: Utc::now(),
    }
}

pub async fn create_survey(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateSurveyRequest>,
) -> Result<(StatusCode, Json<Survey>), (StatusCode, String)> {
    let user_id = require_user(&headers)?;

    let survey = build_survey(user_id, payload);
    state
        .cosmos
        .create_item(&survey.user_id, &survey)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok((StatusCode::CREATED, Json(survey)))
}

pub async fn list_surveys(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Survey>>, (StatusCode, String)> {
    let user_id = require_user(&headers)?;

    let mut surveys: Vec<Survey> = state
        .cosmos
        .query_items(
            "SELECT * FROM c WHERE c.doc_type = 'survey' AND (c.userId = @userId OR c.userId = 'lambda-import')",
            vec![("@userId", json!(user_id))],
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    surveys.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(Json(surveys))
}

pub async fn get_public_survey(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Survey>, (StatusCode, String)> {
    let mut surveys: Vec<Survey> = state
        .cosmos
        .query_items(
            "SELECT * FROM c WHERE c.id = @id AND c.doc_type = 'survey'",
            vec![("@id", json!(id))],
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    surveys
        .pop()
        .map(Json)
        .ok_or((StatusCode::NOT_FOUND, "Anket bulunamadı".to_string()))
}

pub async fn submit_vote(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<VoteRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let existing: Vec<Survey> = state
        .cosmos
        .query_items(
            "SELECT * FROM c WHERE c.id = @id AND c.doc_type = 'survey'",
            vec![("@id", json!(id))],
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    if existing.is_empty() {
        return Err((StatusCode::NOT_FOUND, "Anket bulunamadı".to_string()));
    }

    let vote = VoteRecord {
        id: Uuid::new_v4().to_string(),
        partition_key: id.clone(),
        doc_type: "vote".to_string(),
        survey_id: id,
        answers: payload.answers,
        created_at: Utc::now(),
    };

    state
        .cosmos
        .create_item(&vote.partition_key, &vote)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(StatusCode::CREATED)
}

pub async fn get_survey_results(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<SurveyResultsResponse>, (StatusCode, String)> {
    let user_id = require_user(&headers)?;

    let mut surveys: Vec<Survey> = state
        .cosmos
        .query_items(
            "SELECT * FROM c WHERE c.id = @id AND c.doc_type = 'survey'",
            vec![("@id", json!(id))],
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let survey = surveys
        .pop()
        .ok_or((StatusCode::NOT_FOUND, "Anket bulunamadı".to_string()))?;

    if survey.user_id != user_id && survey.user_id != "lambda-import" {
        return Err((
            StatusCode::FORBIDDEN,
            "Bu anketin sonuçlarını sadece anket sahibi görebilir.".to_string(),
        ));
    }

    let responses: Vec<VoteRecord> = state
        .cosmos
        .query_items(
            "SELECT * FROM c WHERE c.userId = @surveyId AND c.doc_type = 'vote'",
            vec![("@surveyId", json!(survey.id))],
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let total_responses = responses.len();

    let results = survey
        .questions
        .iter()
        .map(|q| {
            let mut counts: HashMap<&str, usize> = HashMap::new();
            let mut total_answers = 0usize;

            for resp in &responses {
                if let Some(ans) = resp.answers.get(&q.id) {
                    *counts.entry(ans.as_str()).or_insert(0) += 1;
                    total_answers += 1;
                }
            }

            let stats = q
                .options
                .iter()
                .map(|opt| {
                    let count = *counts.get(opt.as_str()).unwrap_or(&0);
                    let percentage = if total_answers > 0 {
                        ((count as f64 / total_answers as f64) * 1000.0).round() / 10.0
                    } else {
                        0.0
                    };
                    OptionStat {
                        option: opt.clone(),
                        count,
                        percentage,
                    }
                })
                .collect();

            QuestionResult {
                question_id: q.id.clone(),
                text: q.text.clone(),
                question_type: q.question_type.clone(),
                total_answers,
                stats,
            }
        })
        .collect();

    Ok(Json(SurveyResultsResponse {
        survey_id: survey.id,
        title: survey.title,
        total_responses,
        results,
    }))
}
