//! Core domain types for the Quantitative Research SDK.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ─── Market Data ─────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OHLCV {
    pub timestamp: DateTime<Utc>,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tick {
    pub timestamp: DateTime<Utc>,
    pub pair: String,
    pub bid: f64,
    pub ask: f64,
    pub volume: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketSnapshot {
    pub pair: String,
    pub timestamp: DateTime<Utc>,
    pub price: f64,
    pub bid: f64,
    pub ask: f64,
    pub market_state: MarketState,
    pub data_age_seconds: i64,
}

// ─── Market State ────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MarketState {
    Regular,
    PreMarket,
    PostMarket,
    Closed,
    Holiday,
    Unknown,
}

impl std::fmt::Display for MarketState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Regular => write!(f, "REGULAR"),
            Self::PreMarket => write!(f, "PRE_MARKET"),
            Self::PostMarket => write!(f, "POST_MARKET"),
            Self::Closed => write!(f, "CLOSED"),
            Self::Holiday => write!(f, "HOLIDAY"),
            Self::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

// ─── Indicator Results ───────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndicatorResult {
    pub name: String,
    pub value: f64,
    pub signal: SignalDirection,
    pub metadata: HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SignalDirection {
    Bullish,
    Bearish,
    Neutral,
    Overbought,
    Oversold,
    StrongBullish,
    StrongBearish,
}

impl SignalDirection {
    pub fn is_bullish(&self) -> bool {
        matches!(self, Self::Bullish | Self::StrongBullish)
    }
    pub fn is_bearish(&self) -> bool {
        matches!(self, Self::Bearish | Self::StrongBearish)
    }
}

// ─── Analysis Results ───────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendAnalysis {
    pub direction: SignalDirection,
    pub confidence: f64,         // 0.0 - 1.0
    pub indicators: Vec<IndicatorResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendStrengthAnalysis {
    pub strength: TrendStrength,
    pub score: f64,              // 0.0 - 100.0
    pub indicators: Vec<IndicatorResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TrendStrength {
    Weak,
    Moderate,
    Strong,
    VeryStrong,
    Extreme,
}

impl std::fmt::Display for TrendStrength {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Weak => write!(f, "WEAK"),
            Self::Moderate => write!(f, "MODERATE"),
            Self::Strong => write!(f, "STRONG"),
            Self::VeryStrong => write!(f, "VERY_STRONG"),
            Self::Extreme => write!(f, "EXTREME"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MomentumAnalysis {
    pub direction: SignalDirection,
    pub strength: f64,
    pub indicators: Vec<IndicatorResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolatilityAnalysis {
    pub regime: VolatilityRegime,
    pub value: f64,
    pub indicators: Vec<IndicatorResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VolatilityRegime {
    Low,
    Normal,
    High,
    Extreme,
}

impl std::fmt::Display for VolatilityRegime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Low => write!(f, "LOW"),
            Self::Normal => write!(f, "NORMAL"),
            Self::High => write!(f, "HIGH"),
            Self::Extreme => write!(f, "EXTREME"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstitutionalAnalysis {
    pub bias: SignalDirection,
    pub confidence: f64,
    pub indicators: Vec<IndicatorResult>,
}

// ─── Scoring & Decision ─────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantScore {
    pub overall: f64,            // 0.0 - 100.0
    pub trend: f64,
    pub trend_strength: f64,
    pub momentum: f64,
    pub volatility: f64,
    pub institutional: f64,
    pub breakdown: HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Decision {
    pub action: TradeAction,
    pub confidence: f64,
    pub reasoning: Vec<String>,
    pub contributing_factors: Vec<Factor>,
    pub score: QuantScore,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TradeAction {
    StrongBuy,
    Buy,
    Hold,
    Sell,
    StrongSell,
}

impl std::fmt::Display for TradeAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StrongBuy => write!(f, "STRONG_BUY"),
            Self::Buy => write!(f, "BUY"),
            Self::Hold => write!(f, "HOLD"),
            Self::Sell => write!(f, "SELL"),
            Self::StrongSell => write!(f, "STRONG_SELL"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Factor {
    pub name: String,
    pub weight: f64,
    pub contribution: f64,
    pub direction: SignalDirection,
}

// ─── Signal ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub id: String,
    pub pair: String,
    pub timestamp: DateTime<Utc>,
    pub action: TradeAction,
    pub score: QuantScore,
    pub decision: Decision,
    pub entry_price: Option<f64>,
    pub stop_loss: Option<f64>,
    pub take_profit: Vec<f64>,
}

// ─── Matrix ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixRule {
    pub id: String,
    pub name: String,
    pub condition: String,
    pub weight: f64,
    pub direction: SignalDirection,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixConfig {
    pub rules: Vec<MatrixRule>,
    pub thresholds: HashMap<String, f64>,
}

// ─── Supported Pairs ────────────────────────────────────

pub const FOREX_PAIRS: &[&str] = &[
    "EUR/USD", "GBP/USD", "USD/JPY", "USD/CHF",
    "AUD/USD", "USD/CAD", "NZD/USD",
    "EUR/GBP", "EUR/JPY", "GBP/JPY",
];
