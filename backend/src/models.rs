use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum QuestionType {
    Binary,
    MultipleChoice,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    pub text: String,
    pub question_type: QuestionType,
    pub options: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Survey {
    pub id: String,
    #[serde(rename = "userId")]
    pub user_id: String, // Cosmos DB partition key (/userId)
    pub doc_type: String, // "survey"
    pub title: String,
    pub description: Option<String>,
    pub questions: Vec<Question>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoteRecord {
    pub id: String,
    #[serde(rename = "userId")]
    pub partition_key: String, // Oylarda partition key = survey_id
    pub doc_type: String,      // "vote"
    pub survey_id: String,
    pub answers: HashMap<String, String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateQuestionInput {
    pub text: String,
    pub question_type: QuestionType,
    pub options: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSurveyRequest {
    pub title: String,
    pub description: Option<String>,
    pub questions: Vec<CreateQuestionInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoteRequest {
    pub answers: HashMap<String, String>,
}

#[derive(Debug, Serialize)]
pub struct OptionStat {
    pub option: String,
    pub count: usize,
    pub percentage: f64,
}

#[derive(Debug, Serialize)]
pub struct QuestionResult {
    pub question_id: String,
    pub text: String,
    pub question_type: QuestionType,
    pub total_answers: usize,
    pub stats: Vec<OptionStat>,
}

#[derive(Debug, Serialize)]
pub struct SurveyResultsResponse {
    pub survey_id: String,
    pub title: String,
    pub total_responses: usize,
    pub results: Vec<QuestionResult>,
}

#[derive(Debug, Serialize)]
pub struct PresignResponse {
    pub upload_url: String,
    pub key: String,
}
