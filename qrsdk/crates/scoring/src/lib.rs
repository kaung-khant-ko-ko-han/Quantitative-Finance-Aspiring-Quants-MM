//! Quant Score Engine — Combines all analysis engines into a unified score.

use qrsdk_core::types::*;
use qrsdk_core::traits::*;
use std::collections::HashMap;

pub struct QuantScoreEngine;

impl QuantScoreEngine {
    pub fn new() -> Self { Self }
}

impl ScoringEngine for QuantScoreEngine {
    fn score(&self, analyses: &[AnalysisSummary]) -> QuantScore {
        let mut breakdown = HashMap::new();
        let mut trend_score = 50.0;
        let mut strength_score = 50.0;
        let mut momentum_score = 50.0;
        let mut volatility_score = 50.0;
        let mut institutional_score = 50.0;

        for a in analyses {
            let score = a.confidence * 100.0;
            let base = if a.direction.is_bullish() { score } else { -score };

            match a.engine.as_str() {
                "TREND_ENGINE" => { trend_score = 50.0 + base / 2.0; }
                "STRENGTH_ENGINE" => { strength_score = 50.0 + base / 2.0; }
                "MOMENTUM_ENGINE" => { momentum_score = 50.0 + base / 2.0; }
                "VOLATILITY_ENGINE" => { volatility_score = 50.0 - base / 2.0; }
                "INSTITUTIONAL_ENGINE" => { institutional_score = 50.0 + base / 2.0; }
                _ => {}
            }
        }

        // Weighted overall score
        let overall = (trend_score * 0.25 + strength_score * 0.15
                     + momentum_score * 0.15 + volatility_score * 0.10
                     + institutional_score * 0.35)
                     .clamp(0.0, 100.0);

        breakdown.insert("trend_weight".into(), trend_score);
        breakdown.insert("strength_weight".into(), strength_score);
        breakdown.insert("momentum_weight".into(), momentum_score);
        breakdown.insert("volatility_weight".into(), volatility_score);
        breakdown.insert("institutional_weight".into(), institutional_score);

        QuantScore {
            overall: (overall * 100.0).round() / 100.0,
            trend: (trend_score * 100.0).round() / 100.0,
            trend_strength: (strength_score * 100.0).round() / 100.0,
            momentum: (momentum_score * 100.0).round() / 100.0,
            volatility: (volatility_score * 100.0).round() / 100.0,
            institutional: (institutional_score * 100.0).round() / 100.0,
            breakdown,
        }
    }
}
