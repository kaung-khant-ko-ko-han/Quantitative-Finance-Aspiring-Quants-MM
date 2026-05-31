//! Volatility Engine — Determines volatility regime from ATR, BB, HV.

use qrsdk_core::types::*;
use qrsdk_core::traits::{AnalysisEngine, AnalysisSummary};
use std::collections::HashMap;

pub struct VolatilityEngine;

impl VolatilityEngine {
    pub fn new() -> Self { Self }
}

impl AnalysisEngine for VolatilityEngine {
    fn name(&self) -> &'static str { "VOLATILITY_ENGINE" }

    fn analyze(&self, indicators: &[IndicatorResult]) -> AnalysisSummary {
        let mut vol_score: f64 = 50.0;
        let mut weight_sum: f64 = 0.0;

        for ind in indicators {
            match ind.name.as_str() {
                "ATR(14)" | "ATR" => { weight_sum += 2.0; },
                "HV(21)" | "HV" => {
                    let w = 3.0;
                    weight_sum += w;
                    if ind.value > 30.0 { vol_score += 20.0 * w; }
                    else if ind.value > 20.0 { vol_score += 10.0 * w; }
                    else { vol_score -= 5.0 * w; }
                },
                "BB" => {
                    let w = 2.0;
                    weight_sum += w;
                    let bw = ind.metadata.get("bandwidth").copied().unwrap_or(0.0);
                    if bw > 0.05 { vol_score += 15.0 * w; }
                }
                _ => {}
            }
        }

        let regime = if vol_score > 75.0 { VolatilityRegime::Extreme }
                    else if vol_score > 60.0 { VolatilityRegime::High }
                    else if vol_score > 35.0 { VolatilityRegime::Normal }
                    else { VolatilityRegime::Low };

        let confidence = (vol_score / 100.0).clamp(0.0_f64, 1.0_f64);
        let direction = if vol_score > 50.0 { SignalDirection::Bearish }
                        else { SignalDirection::Bullish };

        let mut details = HashMap::new();
        details.insert("volatility_score".into(), vol_score);

        AnalysisSummary { engine: self.name().into(), direction, confidence, details }
    }
}
