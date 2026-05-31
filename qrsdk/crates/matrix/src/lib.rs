//! Cause & Effect Matrix Engine — Configurable evidence-based analysis.
//! Rules are defined via JSON/YAML, NOT hardcoded.

use std::collections::HashMap;
use qrsdk_core::types::*;
use qrsdk_core::traits::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RuleDefinition {
    pub id: String,
    pub name: String,
    pub condition: String,
    pub indicator: String,
    pub operator: String,       // ">", "<", ">=", "<=", "==", "crossed_above", "crossed_below"
    pub value: f64,
    pub weight: f64,
    pub direction: String,      // "bullish", "bearish"
    pub category: String,       // "trend", "strength", "momentum", "volatility", "institutional"
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MatrixConfig {
    pub name: String,
    pub rules: Vec<RuleDefinition>,
    pub thresholds: HashMap<String, f64>,
}

// ─── Default Rules ───────────────────────────────────────

pub fn default_rules() -> Vec<RuleDefinition> {
    vec![
        RuleDefinition { id: "EMA_CROSS".into(), name: "EMA 12/50 Crossover".into(), condition: "ema_12 > ema_50".into(), indicator: "EMA".into(), operator: ">".into(), value: 0.0, weight: 10.0, direction: "bullish".into(), category: "trend".into() },
        RuleDefinition { id: "PRICE_VWAP".into(), name: "Price > VWAP".into(), condition: "price > vwap".into(), indicator: "VWAP".into(), operator: ">".into(), value: 0.0, weight: 10.0, direction: "bullish".into(), category: "institutional".into() },
        RuleDefinition { id: "ADX_STRONG".into(), name: "ADX > 25".into(), condition: "adx_14 > 25".into(), indicator: "ADX".into(), operator: ">".into(), value: 25.0, weight: 15.0, direction: "bullish".into(), category: "strength".into() },
        RuleDefinition { id: "RSI_BULL".into(), name: "RSI > 50".into(), condition: "rsi_14 > 50".into(), indicator: "RSI".into(), operator: ">".into(), value: 50.0, weight: 5.0, direction: "bullish".into(), category: "momentum".into() },
        RuleDefinition { id: "ICHIMOKU_BULL".into(), name: "Ichimoku Bullish".into(), condition: "tenkan > kijun".into(), indicator: "ICHIMOKU".into(), operator: ">".into(), value: 0.0, weight: 15.0, direction: "bullish".into(), category: "trend".into() },
        RuleDefinition { id: "SUPERTREND_BULL".into(), name: "SuperTrend Up".into(), condition: "super_trend == up".into(), indicator: "SUPERTREND".into(), operator: "==".into(), value: 1.0, weight: 12.0, direction: "bullish".into(), category: "trend".into() },
        RuleDefinition { id: "FVG_BULL".into(), name: "Bullish FVG".into(), condition: "fvg_bullish > 0".into(), indicator: "FVG".into(), operator: ">".into(), value: 0.0, weight: 10.0, direction: "bullish".into(), category: "institutional".into() },
        // Bearish rules
        RuleDefinition { id: "EMA_BEAR".into(), name: "EMA 12/50 Bearish".into(), condition: "ema_12 < ema_50".into(), indicator: "EMA".into(), operator: "<".into(), value: 0.0, weight: 10.0, direction: "bearish".into(), category: "trend".into() },
        RuleDefinition { id: "PRICE_VWAP_BEAR".into(), name: "Price < VWAP".into(), condition: "price < vwap".into(), indicator: "VWAP".into(), operator: "<".into(), value: 0.0, weight: 10.0, direction: "bearish".into(), category: "institutional".into() },
        RuleDefinition { id: "RSI_BEAR".into(), name: "RSI < 50".into(), condition: "rsi_14 < 50".into(), indicator: "RSI".into(), operator: "<".into(), value: 50.0, weight: 5.0, direction: "bearish".into(), category: "momentum".into() },
        RuleDefinition { id: "FVG_BEAR".into(), name: "Bearish FVG".into(), condition: "fvg_bearish > 0".into(), indicator: "FVG".into(), operator: ">".into(), value: 0.0, weight: 10.0, direction: "bearish".into(), category: "institutional".into() },
    ]
}

pub struct MatrixEngine;

impl MatrixEngine {
    pub fn new() -> Self { Self }
}

impl qrsdk_core::traits::MatrixEngine for MatrixEngine {
    fn evaluate(&self, rules: &[MatrixRule], data: &[OHLCV], indicators: &[IndicatorResult]) -> MatrixVerdict {
        let mut bullish = 0.0;
        let mut bearish = 0.0;
        let mut contributing = Vec::new();

        // Build lookup from indicator results
        let mut ind_map: HashMap<&str, &IndicatorResult> = HashMap::new();
        for ind in indicators {
            let base_name = ind.name.split('(').next().unwrap_or(&ind.name);
            ind_map.entry(base_name).or_insert(ind);
        }

        for rule in rules {
            let matched = ind_map.get(rule.name.as_str()).or_else(|| {
                let base = rule.name.split('(').next().unwrap_or(&rule.name);
                ind_map.get(base)
            });

            if let Some(ind) = matched {
                let condition_met = match rule.direction {
                    SignalDirection::Bullish | SignalDirection::StrongBullish => true,
                    SignalDirection::Bearish | SignalDirection::StrongBearish => false,
                    _ => continue,
                };

                if condition_met {
                    match ind.signal {
                        SignalDirection::Bullish | SignalDirection::StrongBullish => {
                            bullish += rule.weight;
                            contributing.push(rule.name.clone());
                        },
                        SignalDirection::Bearish | SignalDirection::StrongBearish => {
                            bearish += rule.weight;
                            contributing.push(rule.name.clone());
                        },
                        _ => {}
                    }
                }
            }
        }

        let net = if bullish + bearish > 0.0 { (bullish - bearish) / (bullish + bearish).max(1.0) } else { 0.0 };

        MatrixVerdict {
            bullish_evidence: bullish,
            bearish_evidence: bearish,
            net_score: net * 100.0,
            contributing_rules: contributing,
        }
    }
}
