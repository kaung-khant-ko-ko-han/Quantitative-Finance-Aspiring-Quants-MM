//! API Route handlers.

use axum::{
    extract::Path,
    http::StatusCode,
    Json,
};
use serde_json::{json, Value};
use std::sync::Arc;
use qrsdk_research::QuantResearch;

pub struct AppState {
    pub research: QuantResearch,
}

/// GET / — Health check
pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "qrsdk-api",
        "version": "0.1.0",
    }))
}

/// GET /indicators — List all available indicators
pub async fn list_indicators(
    state: axum::extract::State<Arc<AppState>>,
) -> Json<Value> {
    let indicators = state.research.indicators_list();
    Json(json!({
        "count": indicators.len(),
        "indicators": indicators,
    }))
}

/// GET /analyze/:pair — Quick analysis for a pair
pub async fn analyze_pair(
    state: axum::extract::State<Arc<AppState>>,
    Path(pair): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    // Quick demo analysis with synthetic data
    // In production, this fetches from market data provider
    let now = chrono::Utc::now();
    let mut data = Vec::new();
    let mut price = 1.08;
    for i in 0..200 {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        price += rng.gen_range(-0.002..0.002);
        data.push(qrsdk_core::types::OHLCV {
            timestamp: now - chrono::Duration::hours(200 - i as i64),
            open: price,
            high: price + rng.gen_range(0.0..0.003),
            low: price - rng.gen_range(0.0..0.003),
            close: price,
            volume: rng.gen_range(100.0..10000.0),
        });
    }

    let result = state.research.analyze(&data, &pair, "h1");
    Ok(Json(result))
}
