//! Trend Strength Engine — Aggregates ADX, DMI, Choppiness into strength score.

use qrsdk_core::types::*;
use qrsdk_core::traits::{AnalysisEngine, AnalysisSummary};
use std::collections::HashMap;

pub struct TrendStrengthEngine;

impl TrendStrengthEngine {
    pub fn new() -> Self { Self }
}

impl AnalysisEngine for TrendStrengthEngine {
    fn name(&self) -> &'static str { "STRENGTH_ENGINE" }

    fn analyze(&self, indicators: &[IndicatorResult]) -> AnalysisSummary {
        let mut score: f64 = 50.0;  // Neutral base
        let mut weight_sum: f64 = 0.0;

        for ind in indicators {
            match ind.name.as_str() {
                "ADX(14)" => {
                    let w = 4.0;
                    weight_sum += w;
                    if ind.value > 50.0 { score += 25.0 * w; }
                    else if ind.value > 35.0 { score += 15.0 * w; }
                    else if ind.value > 25.0 { score += 5.0 * w; }
                    else { score -= 5.0 * w; }
                },
                "CHOP" => {
                    let w = 2.0;
                    weight_sum += w;
                    if ind.value < 30.0 { score += 10.0 * w; }  // Not choppy = trending
                    else if ind.value > 60.0 { score -= 5.0 * w; }  // Choppy
                },
                _ => {}
            }
        }

        let confidence = (score / 100.0_f64).clamp(0.0, 1.0);
        let strength = if score > 80.0 { TrendStrength::Extreme }
                      else if score > 65.0 { TrendStrength::VeryStrong }
                      else if score > 50.0 { TrendStrength::Strong }
                      else if score > 35.0 { TrendStrength::Moderate }
                      else { TrendStrength::Weak };

        let direction = if score > 50.0 { SignalDirection::Bullish }
                        else { SignalDirection::Bearish };

        let mut details = HashMap::new();
        details.insert("strength_score".into(), score);
        details.insert("strength_label".into(), format!("{}", strength).parse().unwrap_or(0.0));

        AnalysisSummary { engine: self.name().into(), direction, confidence, details }
    }
}
