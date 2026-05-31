use qrsdk_core::types::*;
use qrsdk_core::enums::*;
use qrsdk_core::traits::Engine;
use qrsdk_core::error::Result;

pub struct TrendStrengthEngine;

impl TrendStrengthEngine {
    pub fn new() -> Self { Self }
}

impl Engine for TrendStrengthEngine {
    type Input = serde_json::Value;
    type Output = TrendStrengthAnalysis;

    fn name(&self) -> &'static str { "TrendStrengthEngine" }

    fn analyze(&self, input: &Self::Input) -> Result<Self::Output> {
        let mut score = 0.0_f64;
        let mut reasons = Vec::new();
        let mut adx_val = 0.0;

        // ADX scoring
        if let Some(adx) = input.get("adx_14").and_then(|v| v.as_f64()) {
            adx_val = adx;
            if adx > 40.0 {
                score += 40.0;
                reasons.push(format!("ADX > 40 ({:.1}) — strong trend", adx));
            } else if adx > 25.0 {
                score += 20.0;
                reasons.push(format!("ADX > 25 ({:.1}) — trending", adx));
            } else if adx > 20.0 {
                score += 5.0;
                reasons.push(format!("ADX {:.1} — emerging trend", adx));
            } else {
                reasons.push(format!("ADX {:.1} — weak trend", adx));
            }
        }

        // DI+ vs DI-
        if let Some(di_plus) = input.get("di_plus").and_then(|v| v.as_f64()) {
            if let Some(di_minus) = input.get("di_minus").and_then(|v| v.as_f64()) {
                if di_plus > di_minus {
                    score += 10.0;
                    reasons.push(format!("DI+ ({:.1}) > DI- ({:.1})", di_plus, di_minus));
                } else {
                    score -= 10.0;
                    reasons.push(format!("DI- ({:.1}) > DI+ ({:.1})", di_minus, di_plus));
                }
            }
        }

        // Vortex
        if let Some(vi_plus) = input.get("vi_plus").and_then(|v| v.as_f64()) {
            if let Some(vi_minus) = input.get("vi_minus").and_then(|v| v.as_f64()) {
                if vi_plus > vi_minus {
                    score += 10.0;
                    reasons.push("Vortex positive cross".to_string());
                }
            }
        }

        // Choppiness Index
        if let Some(chop) = input.get("choppiness").and_then(|v| v.as_f64()) {
            if chop < 38.0 {
                score += 15.0;
                reasons.push(format!("Choppiness {:.1} < 38 — strong trend", chop));
            } else if chop > 60.0 {
                reasons.push(format!("Choppiness {:.1} > 60 — choppy/ranging", chop));
            } else {
                reasons.push(format!("Choppiness {:.1} — neutral", chop));
            }
        }

        // R-squared
        if let Some(r2) = input.get("r_squared").and_then(|v| v.as_f64()) {
            if r2 > 0.7 {
                score += 15.0;
                reasons.push(format!("R² > 0.7 ({:.3}) — strong linear trend", r2));
            } else if r2 > 0.4 {
                score += 5.0;
                reasons.push(format!("R² {:.3} — moderate trend fit", r2));
            }
        }

        // Normalize to 0-100
        let normalized = score.max(0.0).min(100.0);

        let strength = if normalized >= 70.0 {
            TrendStrength::VeryStrong
        } else if normalized >= 40.0 {
            TrendStrength::Strong
        } else if normalized >= 20.0 {
            TrendStrength::Moderate
        } else {
            TrendStrength::Weak
        };

        Ok(TrendStrengthAnalysis {
            strength,
            adx_value: adx_val,
            score: normalized,
            reasons,
        })
    }
}
