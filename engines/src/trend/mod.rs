use qrsdk_core::types::TrendAnalysis;
use qrsdk_core::enums::TrendDirection;
use qrsdk_core::traits::Engine;
use qrsdk_core::error::Result;

pub struct TrendEngine;

impl TrendEngine {
    pub fn new() -> Self { Self }
}

impl Engine for TrendEngine {
    type Input = serde_json::Value;
    type Output = TrendAnalysis;

    fn name(&self) -> &'static str { "TrendEngine" }

    fn analyze(&self, input: &Self::Input) -> Result<Self::Output> {
        let mut score = 0.0_f64;
        let mut reasons = Vec::new();

        // EMA20 vs EMA50
        if let Some(ema20) = input.get("ema_20").and_then(|v| v.as_f64()) {
            if let Some(ema50) = input.get("ema_50").and_then(|v| v.as_f64()) {
                if ema20 > ema50 {
                    score += 10.0;
                    reasons.push(format!("EMA20 ({:.5}) > EMA50 ({:.5})", ema20, ema50));
                } else {
                    score -= 10.0;
                    reasons.push(format!("EMA20 ({:.5}) < EMA50 ({:.5})", ema20, ema50));
                }
            }
        }

        // EMA50 vs EMA200
        if let Some(ema50) = input.get("ema_50").and_then(|v| v.as_f64()) {
            if let Some(ema200) = input.get("ema_200").and_then(|v| v.as_f64()) {
                if ema50 > ema200 {
                    score += 10.0;
                    reasons.push(format!("EMA50 ({:.5}) > EMA200 ({:.5})", ema50, ema200));
                } else {
                    score -= 10.0;
                    reasons.push(format!("EMA50 ({:.5}) < EMA200 ({:.5})", ema50, ema200));
                }
            }
        }

        // Price vs VWAP
        if let Some(price) = input.get("price").and_then(|v| v.as_f64()) {
            if let Some(vwap) = input.get("vwap").and_then(|v| v.as_f64()) {
                if price > vwap {
                    score += 10.0;
                    reasons.push(format!("Price {:.5} > VWAP {:.5}", price, vwap));
                } else {
                    score -= 10.0;
                    reasons.push(format!("Price {:.5} < VWAP {:.5}", price, vwap));
                }
            }
        }

        // SuperTrend
        if let Some(st) = input.get("supertrend").and_then(|v| v.as_str()) {
            if st == "bullish" {
                score += 10.0;
                reasons.push("SuperTrend: Bullish".to_string());
            } else {
                score -= 10.0;
                reasons.push("SuperTrend: Bearish".to_string());
            }
        }

        // Parabolic SAR
        if let Some(sar) = input.get("sar").and_then(|v| v.as_str()) {
            if sar == "bullish" {
                score += 5.0;
                reasons.push("Parabolic SAR: Bullish".to_string());
            } else {
                score -= 5.0;
                reasons.push("Parabolic SAR: Bearish".to_string());
            }
        }

        // Aroon
        if let Some(au) = input.get("aroon_up").and_then(|v| v.as_f64()) {
            if let Some(ad) = input.get("aroon_down").and_then(|v| v.as_f64()) {
                if au > ad {
                    score += 5.0;
                    reasons.push(format!("Aroon Up ({:.0}) > Down ({:.0})", au, ad));
                } else if ad > au {
                    score -= 5.0;
                    reasons.push(format!("Aroon Down ({:.0}) > Up ({:.0})", ad, au));
                }
            }
        }

        // Linear Regression Slope
        if let Some(slope) = input.get("regression_slope").and_then(|v| v.as_f64()) {
            if slope > 0.0 {
                score += 10.0;
                reasons.push(format!("Regression slope positive ({:.6})", slope));
            } else {
                score -= 10.0;
                reasons.push(format!("Regression slope negative ({:.6})", slope));
            }
        }

        // Normalize: shift from [-60, 60] to [0, 100]
        let normalized = ((score + 60.0) / 120.0 * 100.0).max(0.0).min(100.0);

        let direction = if score > 20.0 {
            TrendDirection::Bullish
        } else if score < -20.0 {
            TrendDirection::Bearish
        } else {
            TrendDirection::Sideways
        };

        Ok(TrendAnalysis {
            direction,
            confidence: normalized,
            score,
            reasons,
        })
    }
}
