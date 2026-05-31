//! Trend strength indicators: ADX, DMI, Vortex, Choppiness Index, etc.

use qrsdk_core::types::*;
use qrsdk_core::traits::Indicator;

// ─── ADX ──────────────────────────────────────────────────

pub struct ADX(pub usize);

impl ADX {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for ADX {
    fn name(&self) -> &'static str { "ADX" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut trs = Vec::new();
        let mut plus_dm = Vec::new();
        let mut minus_dm = Vec::new();

        for i in 1..data.len() {
            let hl = data[i].high - data[i].low;
            let hc = (data[i].high - data[i-1].close).abs();
            let lc = (data[i].low - data[i-1].close).abs();
            trs.push(hl.max(hc).max(lc));

            let up = data[i].high - data[i-1].high;
            let down = data[i-1].low - data[i].low;
            plus_dm.push(if up > down && up > 0.0 { up } else { 0.0 });
            minus_dm.push(if down > up && down > 0.0 { down } else { 0.0 });
        }

        let mut results = Vec::new();
        let mut atr = trs[..self.0].iter().sum::<f64>() / self.0 as f64;
        let mut pdi = plus_dm[..self.0].iter().sum::<f64>() / self.0 as f64 / atr * 100.0;
        let mut ndi = minus_dm[..self.0].iter().sum::<f64>() / self.0 as f64 / atr * 100.0;
        let mut dx = (pdi - ndi).abs() / (pdi + ndi) * 100.0;
        let mut adx_val = dx;

        results.push(IndicatorResult {
            name: format!("ADX({})", self.0), value: adx_val,
            signal: SignalDirection::Neutral, metadata: std::collections::HashMap::new(),
        });

        for i in self.0..trs.len() {
            atr = (atr * (self.0 as f64 - 1.0) + trs[i]) / self.0 as f64;
            pdi = (pdi * (self.0 as f64 - 1.0) + plus_dm[i]) / self.0 as f64 / atr * 100.0;
            ndi = (ndi * (self.0 as f64 - 1.0) + minus_dm[i]) / self.0 as f64 / atr * 100.0;
            dx = (pdi - ndi).abs() / (pdi + ndi) * 100.0;
            adx_val = (adx_val * (self.0 as f64 - 1.0) + dx) / self.0 as f64;

            let direction = if adx_val > 25.0 { SignalDirection::Bullish }
                           else { SignalDirection::Neutral };
            let mut meta = std::collections::HashMap::new();
            meta.insert("di_plus".into(), pdi);
            meta.insert("di_minus".into(), ndi);
            results.push(IndicatorResult {
                name: format!("ADX({})", self.0), value: adx_val,
                signal: direction, metadata: meta,
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.0 * 2 }
}

// ─── Choppiness Index ─────────────────────────────────────

pub struct ChoppinessIndex(pub usize);

impl ChoppinessIndex {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for ChoppinessIndex {
    fn name(&self) -> &'static str { "CHOP" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        let mut tr_sum = 0.0;
        let mut trs = Vec::new();

        for i in 1..data.len() {
            let hl = data[i].high - data[i].low;
            let hc = (data[i].high - data[i-1].close).abs();
            let lc = (data[i].low - data[i-1].close).abs();
            trs.push(hl.max(hc).max(lc));
        }

        for i in 0..data.len() {
            if i < self.0 {
                results.push(IndicatorResult {
                    name: "CHOP".into(), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: std::collections::HashMap::new(),
                });
                continue;
            }
            let sum_tr: f64 = trs[i+1-self.0..i].iter().sum();
            let high_max = data[i+1-self.0..=i].iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
            let low_min = data[i+1-self.0..=i].iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
            let range = high_max - low_min;
            let chop = if range > 0.0 { 100.0 * (sum_tr / range).ln() / (self.0 as f64).ln() } else { 0.0 };
            let direction = if chop > 50.0 { SignalDirection::Bearish } else { SignalDirection::Bullish };

            results.push(IndicatorResult {
                name: "CHOP".into(), value: chop,
                signal: direction, metadata: std::collections::HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.0 + 5 }
}
