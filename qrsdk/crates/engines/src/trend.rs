//! Trend Engine — Aggregates all trend indicators into unified direction + confidence.

use qrsdk_core::types::*;
use qrsdk_core::traits::{AnalysisEngine, AnalysisSummary};
use std::collections::HashMap;

pub struct TrendEngine;

impl TrendEngine {
    pub fn new() -> Self { Self }
}

impl AnalysisEngine for TrendEngine {
    fn name(&self) -> &'static str { "TREND_ENGINE" }

    fn analyze(&self, indicators: &[IndicatorResult]) -> AnalysisSummary {
        let mut bullish_score = 0.0;
        let mut bearish_score = 0.0;
        let mut weight_sum = 0.0;

        // Weight map: different weights for different indicators
        let weights: HashMap<&str, f64> = [
            ("SMA(50)", 2.0), ("SMA(200)", 3.0),
            ("EMA(12)", 1.5), ("EMA(20)", 1.5), ("EMA(50)", 2.0), ("EMA(200)", 3.0),
            ("ICHIMOKU", 4.0), ("SUPERTREND", 3.0),
            ("DONCHIAN", 1.5), ("VWAP", 2.0), ("AROON", 1.5),
        ].iter().cloned().collect();

        for ind in indicators {
            let w = weights.get(ind.name.as_str()).copied().unwrap_or(1.0);
            weight_sum += w;
            match ind.signal {
                SignalDirection::Bullish | SignalDirection::StrongBullish => bullish_score += w,
                SignalDirection::Bearish | SignalDirection::StrongBearish => bearish_score += w,
                _ => {},
            }
        }

        let total: f64 = bullish_score + bearish_score;
        let direction = if total == 0.0 { SignalDirection::Neutral }
                       else if bullish_score / total > 0.6 { SignalDirection::Bullish }
                       else if bearish_score / total > 0.6 { SignalDirection::Bearish }
                       else { SignalDirection::Neutral };

        let confidence = if total > 0.0 { (bullish_score.max(bearish_score) / weight_sum).min(1.0) } else { 0.0 };

        let mut details = HashMap::new();
        details.insert("bullish_weight".into(), bullish_score);
        details.insert("bearish_weight".into(), bearish_score);
        details.insert("total_weight".into(), weight_sum);

        AnalysisSummary { engine: self.name().into(), direction, confidence, details }
    }
}
