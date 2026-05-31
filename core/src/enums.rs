// === Domain Enums ===

/// Trend direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TrendDirection {
    Bullish,
    Bearish,
    Sideways,
}

impl TrendDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            TrendDirection::Bullish => "Bullish",
            TrendDirection::Bearish => "Bearish",
            TrendDirection::Sideways => "Sideways",
        }
    }
}

/// Trend strength measurement
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TrendStrength {
    Weak,
    Moderate,
    Strong,
    VeryStrong,
    Extreme,
}

impl TrendStrength {
    pub fn as_str(&self) -> &'static str {
        match self {
            TrendStrength::Weak => "Weak",
            TrendStrength::Moderate => "Moderate",
            TrendStrength::Strong => "Strong",
            TrendStrength::VeryStrong => "Very Strong",
            TrendStrength::Extreme => "Extreme",
        }
    }
}

/// Momentum state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum MomentumState {
    Bullish,
    Bearish,
    Neutral,
}

impl MomentumState {
    pub fn as_str(&self) -> &'static str {
        match self {
            MomentumState::Bullish => "Bullish Momentum",
            MomentumState::Bearish => "Bearish Momentum",
            MomentumState::Neutral => "Neutral Momentum",
        }
    }
}

/// Volatility level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VolatilityLevel {
    Low,
    Normal,
    High,
    Extreme,
}

impl VolatilityLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            VolatilityLevel::Low => "Low",
            VolatilityLevel::Normal => "Normal",
            VolatilityLevel::High => "High",
            VolatilityLevel::Extreme => "Extreme",
        }
    }
}

/// Institutional bias
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum InstitutionalBias {
    Bullish,
    Bearish,
    Neutral,
}

impl InstitutionalBias {
    pub fn as_str(&self) -> &'static str {
        match self {
            InstitutionalBias::Bullish => "Bullish Bias",
            InstitutionalBias::Bearish => "Bearish Bias",
            InstitutionalBias::Neutral => "Neutral Bias",
        }
    }
}

/// Market regime
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum MarketRegime {
    Trending,
    Ranging,
    Volatile,
    Quiet,
}

/// Trading decision
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Decision {
    Buy,
    Sell,
    Hold,
}

impl Decision {
    pub fn as_str(&self) -> &'static str {
        match self {
            Decision::Buy => "BUY",
            Decision::Sell => "SELL",
            Decision::Hold => "HOLD",
        }
    }
}

/// Trade bias derived from quant score
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TradeBias {
    Buy,
    Sell,
    Neutral,
}

impl TradeBias {
    pub fn as_str(&self) -> &'static str {
        match self {
            TradeBias::Buy => "Buy Bias",
            TradeBias::Sell => "Sell Bias",
            TradeBias::Neutral => "Neutral Bias",
        }
    }
}
