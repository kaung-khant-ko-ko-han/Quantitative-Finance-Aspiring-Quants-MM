//! Momentum Engine — Aggregates RSI, Stochastic, MACD, CCI into momentum direction.

use qrsdk_core::types::*;
use qrsdk_core::traits::{AnalysisEngine, AnalysisSummary};
use std::collections::HashMap;

pub struct MomentumEngine;

impl MomentumEngine {
    pub fn new() -> Self { Self }
}

impl AnalysisEngine for MomentumEngine {
    fn name(&self) -> &'static str { "MOMENTUM_ENGINE" }

    fn analyze(&self, indicators: &[IndicatorResult]) -> AnalysisSummary {
        let mut bullish: f64 = 0.0;
        let mut bearish: f64 = 0.0;
        let mut weight_sum: f64 = 0.0;

        for ind in indicators {
            let w = match ind.name.as_str() {
                "RSI(14)" => 3.0,
                "MACD" => 3.0,
                "STOCH" => 2.0,
                "CCI(20)" => 1.5,
                _ => 0.0,
            };
            if w == 0.0 { continue; }
            weight_sum += w;

            match &ind.signal {
                SignalDirection::Bullish => bullish += w,
                SignalDirection::Bearish => bearish += w,
                SignalDirection::Overbought => bearish += w * 1.5,
                SignalDirection::Oversold => bullish += w * 1.5,
                _ => {}
            }
        }

        let total: f64 = bullish + bearish;
        let direction = if total == 0.0 { SignalDirection::Neutral }
                       else if bullish > bearish { SignalDirection::Bullish }
                       else { SignalDirection::Bearish };
        let confidence = if total > 0.0 { (bullish.max(bearish) / weight_sum).min(1.0_f64) } else { 0.0 };

        let mut details = HashMap::new();
        details.insert("bullish_momentum".into(), bullish);
        details.insert("bearish_momentum".into(), bearish);

        AnalysisSummary { engine: self.name().into(), direction, confidence, details }
    }
}
