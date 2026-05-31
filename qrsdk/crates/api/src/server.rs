//! HTTP Server setup using Axum.

use axum::{
    routing::get,
    Router,
    middleware,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use crate::routes::{AppState, health, list_indicators, analyze_pair};
use qrsdk_research::QuantResearch;

pub async fn start(port: u16) {
    let state = Arc::new(AppState {
        research: QuantResearch::new(),
    });

    let app = Router::new()
        .route("/", get(health))
        .route("/indicators", get(list_indicators))
        .route("/analyze/{pair}", get(analyze_pair))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = format!("0.0.0.0:{}", port);
    tracing::info!("🚀 QRSDK API starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
