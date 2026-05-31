use serde::{Serialize, Deserialize};
use qrsdk_core::types::*;
use qrsdk_core::enums::*;

#[derive(Serialize, Deserialize)]
pub struct AnalyzeRequest {
    pub symbol: String,
    pub bars: Option<usize>,
}

#[derive(Serialize, Deserialize)]
pub struct AnalyzeResponse {
    pub success: bool,
    pub data: Option<QuantAnalysis>,
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct EngineRequest {
    pub engine: String,
    pub indicators: serde_json::Value,
}

#[derive(Serialize, Deserialize)]
pub struct EngineResponse {
    pub success: bool,
    pub engine: String,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub indicators_total: usize,
}
