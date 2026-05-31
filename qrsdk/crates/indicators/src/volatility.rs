//! Volatility indicators: ATR, Bollinger Bands, Keltner, Historical Volatility, etc.

use qrsdk_core::types::*;
use qrsdk_core::traits::Indicator;
use std::collections::HashMap;

// ─── ATR ──────────────────────────────────────────────────

pub struct ATR(pub usize);

impl ATR {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for ATR {
    fn name(&self) -> &'static str { "ATR" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut trs = Vec::new();
        for i in 1..data.len() {
            let hl = data[i].high - data[i].low;
            let hc = (data[i].high - data[i-1].close).abs();
            let lc = (data[i].low - data[i-1].close).abs();
            trs.push(hl.max(hc).max(lc));
        }
        let mut results = Vec::new();
        let mut atr = trs[..self.0].iter().sum::<f64>() / self.0 as f64;
        results.push(IndicatorResult {
            name: format!("ATR({})", self.0), value: atr,
            signal: SignalDirection::Neutral, metadata: HashMap::new(),
        });
        for i in self.0..trs.len() {
            atr = (atr * (self.0 as f64 - 1.0) + trs[i]) / self.0 as f64;
            results.push(IndicatorResult {
                name: format!("ATR({})", self.0), value: atr,
                signal: SignalDirection::Neutral, metadata: HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.0 + 5 }
}

// ─── Bollinger Bands ──────────────────────────────────────

pub struct BollingerBands {
    pub period: usize,
    pub std_dev: f64,
}

impl BollingerBands {
    pub fn new(period: usize, std_dev: f64) -> Self { Self { period, std_dev } }
}

impl Indicator for BollingerBands {
    fn name(&self) -> &'static str { "BB" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < self.period - 1 {
                results.push(IndicatorResult {
                    name: "BB".into(), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: HashMap::new(),
                });
                continue;
            }
            let window = &closes[i+1-self.period..=i];
            let mean = window.iter().sum::<f64>() / self.period as f64;
            let variance = window.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / self.period as f64;
            let std = variance.sqrt();
            let upper = mean + self.std_dev * std;
            let lower = mean - self.std_dev * std;
            let bandwidth = (upper - lower) / mean;
            let percent_b = if upper != lower { (closes[i] - lower) / (upper - lower) } else { 0.5 };
            let direction = if percent_b > 1.0 { SignalDirection::Overbought }
                          else if percent_b < 0.0 { SignalDirection::Oversold }
                          else { SignalDirection::Neutral };
            let mut meta = HashMap::new();
            meta.insert("upper".into(), upper);
            meta.insert("lower".into(), lower);
            meta.insert("bandwidth".into(), bandwidth);
            meta.insert("percent_b".into(), percent_b);
            results.push(IndicatorResult {
                name: "BB".into(), value: closes[i],
                signal: direction, metadata: meta,
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= self.period }
}

// ─── Historical Volatility ────────────────────────────────

pub struct HistoricalVolatility(pub usize);

impl HistoricalVolatility {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for HistoricalVolatility {
    fn name(&self) -> &'static str { "HV" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        let logs: Vec<f64> = data.windows(2).map(|w| (w[1].close / w[0].close).ln()).collect();
        for i in 0..data.len() {
            if i < self.0 {
                results.push(IndicatorResult {
                    name: format!("HV({})", self.0), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: HashMap::new(),
                });
                continue;
            }
            let window = &logs[i+1-self.0..i];
            let mean = window.iter().sum::<f64>() / self.0 as f64;
            let variance = window.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (self.0 - 1) as f64;
            let hv = variance.sqrt() * (252.0_f64).sqrt() * 100.0; // Annualized %
            results.push(IndicatorResult {
                name: format!("HV({})", self.0), value: hv,
                signal: SignalDirection::Neutral, metadata: HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.0 + 5 }
}
