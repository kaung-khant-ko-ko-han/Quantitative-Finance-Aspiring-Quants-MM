//! Research Orchestrator — Runs the full analysis pipeline.
//! Coordinates indicators → engines → matrix → scoring → decision.

use qrsdk_core::types::*;
use qrsdk_core::traits::*;
use qrsdk_indicators::IndicatorRegistry;
use qrsdk_engines::*;
use qrsdk_scoring::QuantScoreEngine;
use qrsdk_decision::DecisionEngine;
use std::collections::HashMap;

pub struct QuantResearch {
    indicators: IndicatorRegistry,
    trend_engine: TrendEngine,
    strength_engine: TrendStrengthEngine,
    momentum_engine: MomentumEngine,
    volatility_engine: VolatilityEngine,
    institutional_engine: InstitutionalEngine,
    scoring_engine: QuantScoreEngine,
    decision_engine: DecisionEngine,
}

impl QuantResearch {
    pub fn new() -> Self {
        Self {
            indicators: IndicatorRegistry::new(),
            trend_engine: TrendEngine::new(),
            strength_engine: TrendStrengthEngine::new(),
            momentum_engine: MomentumEngine::new(),
            volatility_engine: VolatilityEngine::new(),
            institutional_engine: InstitutionalEngine::new(),
            scoring_engine: QuantScoreEngine::new(),
            decision_engine: DecisionEngine::new(),
        }
    }

    /// Run full analysis on market data
    pub fn analyze(&self, data: &[OHLCV], pair: &str, timeframe: &str) -> serde_json::Value {
        // 1. Compute all indicators
        let all_results = self.indicators.compute_all(data);

        // 2. Extract latest indicator values
        let latest: Vec<IndicatorResult> = all_results.iter()
            .filter_map(|(_, results)| results.last().cloned())
            .collect();

        // 3. Run analysis engines
        let analyses = vec![
            self.trend_engine.analyze(&latest),
            self.strength_engine.analyze(&latest),
            self.momentum_engine.analyze(&latest),
            self.volatility_engine.analyze(&latest),
            self.institutional_engine.analyze(&latest),
        ];

        // 4. Score
        let score = self.scoring_engine.score(&analyses);

        // 5. Decide
        let context = MarketContext {
            pair: pair.into(),
            timeframe: timeframe.into(),
            market_state: MarketState::Unknown,
            current_price: data.last().map(|c| c.close).unwrap_or(0.0),
            timestamp: chrono::Utc::now(),
        };
        let decision = self.decision_engine.decide(&score, &context);

        // 6. Build output
        serde_json::json!({
            "pair": pair,
            "timeframe": timeframe,
            "price": data.last().map(|c| c.close),
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "indicator_count": latest.len(),
            "analyses": analyses,
            "score": score,
            "decision": {
                "action": format!("{}", decision.action),
                "confidence": decision.confidence,
                "reasoning": decision.reasoning,
            },
        })
    }

    /// Quick analysis returning structured result
    pub fn quick_analyze(&self, data: &[OHLCV]) -> QuickResult {
        let all_results = self.indicators.compute_all(data);
        let latest: Vec<IndicatorResult> = all_results.iter()
            .filter_map(|(_, results)| results.last().cloned())
            .collect();

        let analyses = vec![
            self.trend_engine.analyze(&latest),
            self.strength_engine.analyze(&latest),
            self.momentum_engine.analyze(&latest),
            self.volatility_engine.analyze(&latest),
            self.institutional_engine.analyze(&latest),
        ];
        let score = self.scoring_engine.score(&analyses);

        QuickResult {
            score: score.overall,
            trend_score: score.trend,
            strength_score: score.trend_strength,
            momentum_score: score.momentum,
            volatility_score: score.volatility,
            institutional_score: score.institutional,
        }
    }

    pub fn indicators_list(&self) -> Vec<&'static str> {
        self.indicators.list()
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct QuickResult {
    pub score: f64,
    pub trend_score: f64,
    pub strength_score: f64,
    pub momentum_score: f64,
    pub volatility_score: f64,
    pub institutional_score: f64,
}
