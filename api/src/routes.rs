use axum::{
    extract::State,
    Json,
    http::StatusCode,
    response::IntoResponse,
};
use std::sync::Arc;
use crate::models::*;
use axum::response::Html;
use qrsdk_terminal::data;
use qrsdk_terminal::analysis;
use qrsdk_core::traits::{Indicator, Engine};
use serde_json::json;

pub struct AppState {
    pub version: String,
}

// GET /health
// GET / — serve dashboard
pub async fn dashboard() -> impl IntoResponse {
    let html = include_str!("../../dashboard/index.html");
    Html(html)
}

pub async fn health(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok".to_string(),
        version: state.version.clone(),
        indicators_total: 59,
    })
}

// POST /analyze
pub async fn analyze(
    State(_state): State<Arc<AppState>>,
    Json(req): Json<AnalyzeRequest>,
) -> impl IntoResponse {
    let bars = req.bars.unwrap_or(200);
    let data = data::generate_synthetic(bars, 1.1000, 0.01);

    match analysis::run_analysis(&req.symbol, &data) {
        Ok(result) => (StatusCode::OK, Json(AnalyzeResponse {
            success: true,
            data: Some(result),
            error: None,
        })),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(AnalyzeResponse {
            success: false,
            data: None,
            error: Some(e.to_string()),
        })),
    }
}

// POST /analyze/csv
pub async fn analyze_csv(
    State(_state): State<Arc<AppState>>,
    Json(req): Json<serde_json::Value>,
) -> impl IntoResponse {
    let symbol = req.get("symbol").and_then(|v| v.as_str()).unwrap_or("UNKNOWN");
    let csv_data = req.get("data").and_then(|v| v.as_str()).unwrap_or("");

    // Parse inline CSV data (OHLCV format)
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_reader(csv_data.as_bytes());

    let mut ohlcv_data = Vec::new();
    for result in reader.records() {
        if let Ok(record) = result {
            if record.len() >= 6 {
                let ts: i64 = record[0].parse().unwrap_or(0);
                let o: f64 = record[1].parse().unwrap_or(0.0);
                let h: f64 = record[2].parse().unwrap_or(0.0);
                let l: f64 = record[3].parse().unwrap_or(0.0);
                let c: f64 = record[4].parse().unwrap_or(0.0);
                let v: f64 = record[5].parse().unwrap_or(0.0);
                ohlcv_data.push(qrsdk_core::types::OHLCV::new(ts, o, h, l, c, v));
            }
        }
    }

    if ohlcv_data.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(AnalyzeResponse {
            success: false,
            data: None,
            error: Some("No valid CSV data provided".into()),
        }));
    }

    match analysis::run_analysis(symbol, &ohlcv_data) {
        Ok(result) => (StatusCode::OK, Json(AnalyzeResponse {
            success: true,
            data: Some(result),
            error: None,
        })),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(AnalyzeResponse {
            success: false,
            data: None,
            error: Some(e.to_string()),
        })),
    }
}

// GET /indicators
pub async fn list_indicators() -> impl IntoResponse {
    let indicators = serde_json::json!({
        "total": 59,
        "categories": {
            "trend": ["SMA", "EMA", "WMA", "VWMA", "HMA", "DEMA", "TEMA", "KAMA", "SMMA", "ZLEMA", "GMMA", "Ichimoku", "SuperTrend", "Parabolic SAR", "Donchian", "Aroon", "LinearRegression"],
            "trend_strength": ["ADX", "DMI", "Vortex", "Choppiness", "R-Squared", "TrendIntensity", "Correlation"],
            "momentum": ["RSI", "MACD", "Stochastic", "Williams %R", "CCI", "TSI", "RMI", "MFI", "ForceIndex", "ElderRay", "EOM", "ROC", "TRIX", "KST", "UltimateOscillator"],
            "volatility": ["ATR", "NATR", "TrueRange", "BollingerBands", "Keltner", "StdDev", "HV", "RV", "Chaikin", "Ulcer", "VolatilityRatio"],
            "institutional": ["VWAP", "AnchoredVWAP", "MVWAP", "VolumeProfile", "CumulativeDelta", "FVG", "OrderBlock", "PremiumDiscount", "LiquidityZones"]
        }
    });
    Json(indicators)
}

// POST /engine
pub async fn run_engine(
    Json(req): Json<EngineRequest>,
) -> impl IntoResponse {
    let result = match req.engine.as_str() {
        "trend" => {
            let e = qrsdk_engines::trend::TrendEngine::new();
            serde_json::to_value(e.analyze(&req.indicators).unwrap_or(
                qrsdk_core::types::TrendAnalysis {
                    direction: qrsdk_core::enums::TrendDirection::Sideways,
                    confidence: 0.0, score: 0.0, reasons: vec!["Engine error".into()],
                }
            )).unwrap_or_default()
        }
        "trend_strength" => {
            let e = qrsdk_engines::trend_strength::TrendStrengthEngine::new();
            serde_json::to_value(e.analyze(&req.indicators).unwrap_or(
                qrsdk_core::types::TrendStrengthAnalysis {
                    strength: qrsdk_core::enums::TrendStrength::Moderate,
                    adx_value: 0.0, score: 0.0, reasons: vec![],
                }
            )).unwrap_or_default()
        }
        "momentum" => {
            let e = qrsdk_engines::momentum::MomentumEngine::new();
            serde_json::to_value(e.analyze(&req.indicators).unwrap_or(
                qrsdk_core::types::MomentumAnalysis {
                    state: qrsdk_core::enums::MomentumState::Neutral,
                    score: 0.0, reasons: vec![],
                }
            )).unwrap_or_default()
        }
        "volatility" => {
            let e = qrsdk_engines::volatility::VolatilityEngine::new();
            serde_json::to_value(e.analyze(&req.indicators).unwrap_or(
                qrsdk_core::types::VolatilityAnalysis {
                    level: qrsdk_core::enums::VolatilityLevel::Normal,
                    atr_value: 0.0, score: 0.0, reasons: vec![],
                }
            )).unwrap_or_default()
        }
        "institutional" => {
            let e = qrsdk_engines::institutional::InstitutionalEngine::new();
            serde_json::to_value(e.analyze(&req.indicators).unwrap_or(
                qrsdk_core::types::InstitutionalAnalysis {
                    bias: qrsdk_core::enums::InstitutionalBias::Neutral,
                    score: 0.0, reasons: vec![],
                }
            )).unwrap_or_default()
        }
        _ => json!({"error": format!("Unknown engine: {}", req.engine)}),
    };

    Json(EngineResponse {
        success: true,
        engine: req.engine,
        result: Some(result),
        error: None,
    })
}
