use qrsdk_core::types::*;
use qrsdk_core::enums::*;
use qrsdk_core::traits::Engine;
use qrsdk_core::error::Result;

pub struct InstitutionalEngine;

impl InstitutionalEngine {
    pub fn new() -> Self { Self }
}

impl Engine for InstitutionalEngine {
    type Input = serde_json::Value;
    type Output = InstitutionalAnalysis;

    fn name(&self) -> &'static str { "InstitutionalEngine" }

    fn analyze(&self, input: &Self::Input) -> Result<Self::Output> {
        let mut score = 0.0_f64;
        let mut reasons = Vec::new();

        // Price vs VWAP
        if let Some(price) = input.get("price").and_then(|v| v.as_f64()) {
            if let Some(vwap) = input.get("vwap").and_then(|v| v.as_f64()) {
                if price > vwap {
                    score += 10.0;
                    let pct = if vwap != 0.0 { (price - vwap) / vwap * 100.0 } else { 0.0 };
                    reasons.push(format!("Price {:.5} > VWAP {:.5} ({:+.2}%)", price, vwap, pct));
                } else {
                    score -= 10.0;
                    let pct = if vwap != 0.0 { (price - vwap) / vwap * 100.0 } else { 0.0 };
                    reasons.push(format!("Price {:.5} < VWAP {:.5} ({:+.2}%)", price, vwap, pct));
                }
            }
        }

        // Premium/Discount zone
        if let Some(prem_ratio) = input.get("premium_ratio").and_then(|v| v.as_f64()) {
            if prem_ratio < -1.0 {
                score += 10.0;
                reasons.push(format!("Discount zone ({:+.2}%)", prem_ratio));
            } else if prem_ratio > 1.0 {
                score -= 10.0;
                reasons.push(format!("Premium zone ({:+.2}%)", prem_ratio));
            }
        }

        // Cumulative Delta
        if let Some(delta) = input.get("cumulative_delta").and_then(|v| v.as_f64()) {
            if delta > 0.0 {
                score += 15.0;
                reasons.push("Positive cumulative delta — buying pressure".to_string());
            } else {
                score -= 15.0;
                reasons.push("Negative cumulative delta — selling pressure".to_string());
            }
        }

        // Volume Profile
        if let Some(poc) = input.get("poc").and_then(|v| v.as_f64()) {
            if let Some(price) = input.get("price").and_then(|v| v.as_f64()) {
                if price > poc {
                    score += 10.0;
                    reasons.push(format!("Price above POC ({:.5})", poc));
                } else {
                    score -= 10.0;
                    reasons.push(format!("Price below POC ({:.5})", poc));
                }
            }
        }

        // Fair Value Gap
        if let Some(fvg_bullish) = input.get("fvg_bullish").and_then(|v| v.as_u64()) {
            if fvg_bullish > 0 {
                score += 10.0;
                reasons.push(format!("Bullish FVG detected ({} gaps)", fvg_bullish));
            }
        }
        if let Some(fvg_bearish) = input.get("fvg_bearish").and_then(|v| v.as_u64()) {
            if fvg_bearish > 0 {
                score -= 10.0;
                reasons.push(format!("Bearish FVG detected ({} gaps)", fvg_bearish));
            }
        }

        // Order Blocks
        if let Some(ob_bullish) = input.get("ob_bullish").and_then(|v| v.as_u64()) {
            if ob_bullish > 0 {
                score += 15.0;
                reasons.push(format!("Bullish order block ({} blocks)", ob_bullish));
            }
        }
        if let Some(ob_bearish) = input.get("ob_bearish").and_then(|v| v.as_u64()) {
            if ob_bearish > 0 {
                score -= 15.0;
                reasons.push(format!("Bearish order block ({} blocks)", ob_bearish));
            }
        }

        let normalized = (score + 50.0).max(0.0).min(100.0);

        let bias = if normalized >= 60.0 {
            InstitutionalBias::Bullish
        } else if normalized <= 40.0 {
            InstitutionalBias::Bearish
        } else {
            InstitutionalBias::Neutral
        };

        Ok(InstitutionalAnalysis {
            bias,
            score: normalized,
            reasons,
        })
    }
}
