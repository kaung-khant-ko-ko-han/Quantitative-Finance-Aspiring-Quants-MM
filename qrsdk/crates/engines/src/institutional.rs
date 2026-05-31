//! Institutional Engine — Aggregates FVG, Order Block, Volume Profile into institutional bias.

use qrsdk_core::types::*;
use qrsdk_core::traits::{AnalysisEngine, AnalysisSummary};
use std::collections::HashMap;

pub struct InstitutionalEngine;

impl InstitutionalEngine {
    pub fn new() -> Self { Self }
}

impl AnalysisEngine for InstitutionalEngine {
    fn name(&self) -> &'static str { "INSTITUTIONAL_ENGINE" }

    fn analyze(&self, indicators: &[IndicatorResult]) -> AnalysisSummary {
        let mut bullish: f64 = 0.0;
        let mut bearish: f64 = 0.0;
        let mut weight_sum: f64 = 0.0;

        for ind in indicators {
            let w = match ind.name.as_str() {
                "FVG" => 3.0,
                "OB" => 3.0,
                "VOLUME_PROFILE" => 2.0,
                _ => 0.0,
            };
            if w == 0.0 { continue; }
            weight_sum += w;

            match ind.signal {
                SignalDirection::Bullish => bullish += w * (ind.metadata.get("strength").copied().unwrap_or(0.5)),
                SignalDirection::Bearish => bearish += w * (ind.metadata.get("strength").copied().unwrap_or(0.5)),
                _ => {}
            }
        }

        let total: f64 = bullish + bearish;
        let direction = if total == 0.0 { SignalDirection::Neutral }
                       else if bullish > bearish { SignalDirection::Bullish }
                       else { SignalDirection::Bearish };
        let confidence = if total > 0.0 { (bullish.max(bearish) / weight_sum.max(1.0)).min(1.0) } else { 0.0 };

        let mut details = HashMap::new();
        details.insert("institutional_bullish".into(), bullish);
        details.insert("institutional_bearish".into(), bearish);

        AnalysisSummary { engine: self.name().into(), direction, confidence, details }
    }
}
