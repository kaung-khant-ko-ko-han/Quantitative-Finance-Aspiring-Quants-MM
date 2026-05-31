use axum::{
    routing::{get, post},
    Router,
    Json,
};
use std::sync::Arc;
use crate::routes::{self, AppState};

pub async fn start(port: u16) {
    let state = Arc::new(AppState {
        version: env!("CARGO_PKG_VERSION").to_string(),
    });

    let app = Router::new()
        .route("/", get(routes::dashboard))
        .route("/health", get(routes::health))
        .route("/analyze", post(routes::analyze))
        .route("/analyze/csv", post(routes::analyze_csv))
        .route("/indicators", get(routes::list_indicators))
        .route("/engine", post(routes::run_engine))
        .with_state(state);

    let addr = format!("0.0.0.0:{}", port);
    println!("QRSDK API server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
