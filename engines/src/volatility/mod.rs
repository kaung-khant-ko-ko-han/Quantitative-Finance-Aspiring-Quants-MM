use qrsdk_core::types::*;
use qrsdk_core::enums::*;
use qrsdk_core::traits::Engine;
use qrsdk_core::error::Result;

pub struct VolatilityEngine;

impl VolatilityEngine {
    pub fn new() -> Self { Self }
}

impl Engine for VolatilityEngine {
    type Input = serde_json::Value;
    type Output = VolatilityAnalysis;

    fn name(&self) -> &'static str { "VolatilityEngine" }

    fn analyze(&self, input: &Self::Input) -> Result<Self::Output> {
        let mut score = 0.0_f64;
        let mut reasons = Vec::new();
        let mut atr_val = 0.0;

        // ATR value
        if let Some(atr) = input.get("atr_14").and_then(|v| v.as_f64()) {
            atr_val = atr;
        }

        // ATR trend (compare current vs previous)
        if let Some(atr_current) = input.get("atr_14").and_then(|v| v.as_f64()) {
            if let Some(atr_prev) = input.get("atr_14_prev").and_then(|v| v.as_f64()) {
                if atr_current > atr_prev * 1.05 {
                    score += 20.0;
                    reasons.push(format!("ATR rising ({:.4} → {:.4})", atr_prev, atr_current));
                } else if atr_current < atr_prev * 0.95 {
                    score -= 10.0;
                    reasons.push(format!("ATR declining ({:.4} → {:.4})", atr_prev, atr_current));
                }
            }
        }

        // Bollinger Band Width
        if let Some(bb_width) = input.get("bb_width").and_then(|v| v.as_f64()) {
            if bb_width > 8.0 {
                score += 20.0;
                reasons.push(format!("BB Width {:.2}% — expanding", bb_width));
            } else if bb_width > 5.0 {
                score += 10.0;
                reasons.push(format!("BB Width {:.2}% — moderate", bb_width));
            } else if bb_width < 3.0 {
                score -= 10.0;
                reasons.push(format!("BB Width {:.2}% — contracting", bb_width));
            }
        }

        // Historical Volatility
        if let Some(hv) = input.get("hv_14").and_then(|v| v.as_f64()) {
            if hv > 30.0 {
                score += 20.0;
                reasons.push(format!("HV {:.1}% — high volatility", hv));
            } else if hv > 20.0 {
                score += 10.0;
                reasons.push(format!("HV {:.1}% — elevated", hv));
            } else if hv < 10.0 {
                score -= 10.0;
                reasons.push(format!("HV {:.1}% — low volatility", hv));
            }
        }

        // Standard Deviation
        if let Some(std_dev) = input.get("std_dev_14").and_then(|v| v.as_f64()) {
            if let Some(price) = input.get("price").and_then(|v| v.as_f64()) {
                let std_pct = if price != 0.0 { std_dev / price * 100.0 } else { 0.0 };
                if std_pct > 2.0 {
                    score += 15.0;
                    reasons.push(format!("Std Dev {:.2}% — wide dispersion", std_pct));
                } else if std_pct < 0.5 {
                    score -= 10.0;
                    reasons.push(format!("Std Dev {:.2}% — tight", std_pct));
                }
            }
        }

        // Volatility Ratio
        if let Some(vr) = input.get("volatility_ratio").and_then(|v| v.as_f64()) {
            if vr > 1.5 {
                score += 10.0;
                reasons.push(format!("Vol Ratio {:.2} — high today", vr));
            }
        }

        let normalized = score.max(0.0).min(100.0);

        let level = if normalized >= 80.0 {
            VolatilityLevel::Extreme
        } else if normalized >= 60.0 {
            VolatilityLevel::High
        } else if normalized >= 30.0 {
            VolatilityLevel::Normal
        } else {
            VolatilityLevel::Low
        };

        Ok(VolatilityAnalysis {
            level,
            atr_value: atr_val,
            score: normalized,
            reasons,
        })
    }
}
