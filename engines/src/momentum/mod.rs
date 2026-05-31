use qrsdk_core::types::*;
use qrsdk_core::enums::*;
use qrsdk_core::traits::Engine;
use qrsdk_core::error::Result;

pub struct MomentumEngine;

impl MomentumEngine {
    pub fn new() -> Self { Self }
}

impl Engine for MomentumEngine {
    type Input = serde_json::Value;
    type Output = MomentumAnalysis;

    fn name(&self) -> &'static str { "MomentumEngine" }

    fn analyze(&self, input: &Self::Input) -> Result<Self::Output> {
        let mut score = 0.0_f64;
        let mut reasons = Vec::new();

        // RSI
        if let Some(rsi) = input.get("rsi_14").and_then(|v| v.as_f64()) {
            if rsi > 60.0 {
                score += 10.0;
                reasons.push(format!("RSI {:.1} > 60 — bullish momentum", rsi));
            } else if rsi < 40.0 {
                score -= 10.0;
                reasons.push(format!("RSI {:.1} < 40 — bearish momentum", rsi));
            } else {
                reasons.push(format!("RSI {:.1} — neutral", rsi));
            }
        }

        // MACD Histogram
        if let Some(macd_hist) = input.get("macd_histogram").and_then(|v| v.as_f64()) {
            if macd_hist > 0.0 {
                score += 15.0;
                reasons.push(format!("MACD Hist > 0 ({:+.4}) — bullish", macd_hist));
            } else {
                score -= 15.0;
                reasons.push(format!("MACD Hist < 0 ({:+.4}) — bearish", macd_hist));
            }
        }

        // Stochastic
        if let Some(stoch_k) = input.get("stoch_k").and_then(|v| v.as_f64()) {
            if stoch_k > 80.0 {
                score += 5.0;
                reasons.push(format!("Stoch K {:.1} > 80 — overbought", stoch_k));
            } else if stoch_k < 20.0 {
                score -= 5.0;
                reasons.push(format!("Stoch K {:.1} < 20 — oversold", stoch_k));
            }
        }

        // ROC
        if let Some(roc) = input.get("roc_14").and_then(|v| v.as_f64()) {
            if roc > 0.0 {
                score += 10.0;
                reasons.push(format!("ROC {:.2}% — positive momentum", roc));
            } else {
                score -= 10.0;
                reasons.push(format!("ROC {:.2}% — negative momentum", roc));
            }
        }

        // MFI
        if let Some(mfi) = input.get("mfi_14").and_then(|v| v.as_f64()) {
            if mfi > 50.0 {
                score += 10.0;
                reasons.push(format!("MFI {:.1} > 50 — bullish money flow", mfi));
            } else {
                score -= 10.0;
                reasons.push(format!("MFI {:.1} < 50 — bearish money flow", mfi));
            }
        }

        // Williams %R
        if let Some(wr) = input.get("williams_r").and_then(|v| v.as_f64()) {
            if wr > -20.0 {
                score += 5.0;
                reasons.push(format!("Williams %R {:.1} — overbought", wr));
            } else if wr < -80.0 {
                score -= 5.0;
                reasons.push(format!("Williams %R {:.1} — oversold", wr));
            }
        }

        // CCI
        if let Some(cci) = input.get("cci_20").and_then(|v| v.as_f64()) {
            if cci > 100.0 {
                score += 5.0;
                reasons.push(format!("CCI {:.1} > 100 — strong momentum", cci));
            } else if cci < -100.0 {
                score -= 5.0;
                reasons.push(format!("CCI {:.1} < -100 — weak momentum", cci));
            }
        }

        let normalized = (score + 60.0).max(0.0).min(100.0);

        let state = if normalized >= 60.0 {
            MomentumState::Bullish
        } else if normalized <= 40.0 {
            MomentumState::Bearish
        } else {
            MomentumState::Neutral
        };

        Ok(MomentumAnalysis {
            state,
            score: normalized,
            reasons,
        })
    }
}
