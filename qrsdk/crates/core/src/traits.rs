//! Core traits for the QRSDK framework.
//! Every module implements these traits for pluggable architecture.

use crate::types::*;

/// Any component that can compute an indicator value.
pub trait Indicator: Send + Sync {
    fn name(&self) -> &'static str;
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult>;
    fn is_ready(&self, data_len: usize) -> bool;
}

/// Any component that performs multi-indicator analysis.
pub trait AnalysisEngine: Send + Sync {
    fn name(&self) -> &'static str;
    fn analyze(&self, indicators: &[IndicatorResult]) -> AnalysisSummary;
}

/// Generic matrix-based evidence engine.
pub trait MatrixEngine: Send + Sync {
    fn evaluate(&self, rules: &[MatrixRule], data: &[OHLCV], indicators: &[IndicatorResult]) -> MatrixVerdict;
}

/// Scoring engine that combines multiple analysis outputs.
pub trait ScoringEngine: Send + Sync {
    fn score(&self, analyses: &[AnalysisSummary]) -> QuantScore;
}

/// Decision engine that produces trade signals.
pub trait DecisionMaker: Send + Sync {
    fn decide(&self, score: &QuantScore, context: &MarketContext) -> Decision;
}

/// Market data provider abstraction.
pub trait MarketDataProvider: Send + Sync {
    fn fetch_historical(&self, pair: &str, timeframe: &str, bars: usize) -> Result<Vec<OHLCV>, String>;
    fn fetch_snapshot(&self, pair: &str) -> Result<MarketSnapshot, String>;
}

/// Serialization for any analysis output.
pub trait AnalysisExport: Serialize {
    fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
    fn to_json_compact(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

// Auto-implement AnalysisExport for all serializable types
impl<T: Serialize> AnalysisExport for T {}

// ─── Supporting Types ───────────────────────────────────

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AnalysisSummary {
    pub engine: String,
    pub direction: SignalDirection,
    pub confidence: f64,
    pub details: std::collections::HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatrixVerdict {
    pub bullish_evidence: f64,
    pub bearish_evidence: f64,
    pub net_score: f64,
    pub contributing_rules: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MarketContext {
    pub pair: String,
    pub timeframe: String,
    pub market_state: MarketState,
    pub current_price: f64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}
