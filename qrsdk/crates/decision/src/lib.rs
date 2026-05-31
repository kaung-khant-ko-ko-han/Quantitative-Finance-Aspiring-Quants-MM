//! Decision Engine — Produces BUY/SELL/HOLD signals with reasoning.

use qrsdk_core::types::*;
use qrsdk_core::traits::*;
use qrsdk_core::traits::DecisionMaker;
use std::collections::HashMap;

pub struct DecisionEngine;

impl DecisionEngine {
    pub fn new() -> Self { Self }
}

impl DecisionMaker for DecisionEngine {
    fn decide(&self, score: &QuantScore, context: &MarketContext) -> Decision {
        let mut reasoning = Vec::new();
        let mut factors = Vec::new();

        // Trend analysis
        if score.trend > 60.0 {
            factors.push(Factor {
                name: "trend".into(), weight: 0.25,
                contribution: score.trend, direction: SignalDirection::Bullish,
            });
            reasoning.push(format!("Bullish trend ({:.1})", score.trend));
        } else if score.trend < 40.0 {
            factors.push(Factor {
                name: "trend".into(), weight: 0.25,
                contribution: 100.0 - score.trend, direction: SignalDirection::Bearish,
            });
            reasoning.push(format!("Bearish trend ({:.1})", score.trend));
        }

        // Trend strength
        if score.trend_strength > 60.0 {
            factors.push(Factor {
                name: "trend_strength".into(), weight: 0.15,
                contribution: score.trend_strength, direction: SignalDirection::Bullish,
            });
            reasoning.push(format!("Strong trend ({:.1})", score.trend_strength));
        }

        // Momentum
        if score.momentum > 60.0 {
            factors.push(Factor {
                name: "momentum".into(), weight: 0.15,
                contribution: score.momentum, direction: SignalDirection::Bullish,
            });
            reasoning.push(format!("Bullish momentum ({:.1})", score.momentum));
        }

        // Volatility
        if score.volatility > 60.0 {
            reasoning.push(format!("High volatility ({:.1}) - risk warning", score.volatility));
        }

        // Institutional
        if score.institutional > 60.0 {
            factors.push(Factor {
                name: "institutional".into(), weight: 0.35,
                contribution: score.institutional, direction: SignalDirection::Bullish,
            });
            reasoning.push(format!("Institutional bullish bias ({:.1})", score.institutional));
        }

        // Final action
        let action = if score.overall >= 75.0 { TradeAction::StrongBuy }
                    else if score.overall >= 60.0 { TradeAction::Buy }
                    else if score.overall <= 25.0 { TradeAction::StrongSell }
                    else if score.overall <= 40.0 { TradeAction::Sell }
                    else { TradeAction::Hold };

        let confidence = (score.overall / 100.0).clamp(0.0, 1.0);

        if reasoning.is_empty() {
            reasoning.push("Mixed signals - no clear direction".into());
        }

        Decision {
            action,
            confidence,
            reasoning,
            contributing_factors: factors,
            score: score.clone(),
        }
    }
}
