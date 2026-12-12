mod auth;
mod config;
mod handlers;
mod models;
mod services;
mod state;

use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};

use crate::{config::Config, state::AppState};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = Config::from_env();
    let port = config.port;
    let state = AppState::new(config).await;

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/health", get(handlers::health::health))
        .route(
            "/api/surveys",
            post(handlers::surveys::create_survey).get(handlers::surveys::list_surveys),
        )
        .route(
            "/api/surveys/{id}/results",
            get(handlers::surveys::get_survey_results),
        )
        .route(
            "/api/public/surveys/{id}",
            get(handlers::surveys::get_public_survey),
        )
        .route(
            "/api/public/surveys/{id}/vote",
            post(handlers::surveys::submit_vote),
        )
        .route(
            "/api/uploads/presign",
            post(handlers::uploads::get_presigned_url),
        )
        .route(
            "/api/internal/webhook/survey-import",
            post(handlers::webhooks::import_survey),
        )
        .with_state(state)
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
