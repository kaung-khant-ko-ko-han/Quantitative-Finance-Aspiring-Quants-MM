use crate::enums::*;

// === Core Data Types ===

/// OHLCV market data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OHLCV {
    pub timestamp: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

impl OHLCV {
    pub fn new(timestamp: i64, open: f64, high: f64, low: f64, close: f64, volume: f64) -> Self {
        Self { timestamp, open, high, low, close, volume }
    }
}

/// Generic indicator result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct IndicatorResult {
    pub name: String,
    pub value: f64,
    pub metadata: Option<serde_json::Value>,
}

/// Trend analysis output
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TrendAnalysis {
    pub direction: TrendDirection,
    pub confidence: f64,        // 0.0 - 100.0
    pub score: f64,
    pub reasons: Vec<String>,
}

/// Trend strength analysis output
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TrendStrengthAnalysis {
    pub strength: TrendStrength,
    pub adx_value: f64,
    pub score: f64,
    pub reasons: Vec<String>,
}

/// Momentum analysis output
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MomentumAnalysis {
    pub state: MomentumState,
    pub score: f64,             // 0.0 - 100.0
    pub reasons: Vec<String>,
}

/// Volatility analysis output
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct VolatilityAnalysis {
    pub level: VolatilityLevel,
    pub atr_value: f64,
    pub score: f64,
    pub reasons: Vec<String>,
}

/// Institutional analysis output
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InstitutionalAnalysis {
    pub bias: InstitutionalBias,
    pub score: f64,
    pub reasons: Vec<String>,
}

/// Unified quant score
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuantScore {
    pub total: f64,             // 0.0 - 100.0
    pub trend_score: f64,
    pub trend_strength_score: f64,
    pub momentum_score: f64,
    pub volatility_score: f64,
    pub institutional_score: f64,
}

/// Decision output
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DecisionOutput {
    pub decision: Decision,
    pub confidence: f64,
    pub quant_score: QuantScore,
    pub reasons: Vec<String>,
    pub contributing_factors: Vec<Factor>,
}

/// A single contributing factor to a decision
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Factor {
    pub name: String,
    pub impact: f64,            // positive = bullish, negative = bearish
    pub description: String,
}

/// Trade signal
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Signal {
    pub timestamp: i64,
    pub symbol: String,
    pub decision: Decision,
    pub confidence: f64,
    pub reasons: Vec<String>,
}

/// Unified quantitative analysis output
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuantAnalysis {
    pub timestamp: i64,
    pub symbol: String,

    // Engine outputs
    pub trend: TrendAnalysis,
    pub trend_strength: TrendStrengthAnalysis,
    pub momentum: MomentumAnalysis,
    pub volatility: VolatilityAnalysis,
    pub institutional: InstitutionalAnalysis,

    // Unified scoring
    pub quant_score: QuantScore,
    pub trade_bias: TradeBias,

    // Final decision
    pub decision: DecisionOutput,
    pub market_regime: MarketRegime,
}
