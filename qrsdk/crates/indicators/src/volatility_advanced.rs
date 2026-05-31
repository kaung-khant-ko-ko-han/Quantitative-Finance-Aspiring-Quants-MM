//! Advanced volatility: NATR, Chaikin Volatility, Ulcer Index, Volatility Ratio, Keltner

use qrsdk_core::types::*;
use qrsdk_core::traits::Indicator;
use std::collections::HashMap;

fn ema_arr(values: &[f64], period: usize) -> Vec<f64> {
    if values.len() < period { return vec![]; }
    let k = 2.0 / (period as f64 + 1.0);
    let mut r = vec![values[..period].iter().sum::<f64>() / period as f64];
    for v in &values[period..] { r.push((v - r.last().unwrap()) * k + r.last().unwrap()); }
    r
}

// ─── NATR (Normalized ATR) ────────────────────────────────

pub struct NATR(pub usize);
impl NATR { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for NATR {
    fn name(&self) -> &'static str { "NATR" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut trs: Vec<f64> = (1..data.len()).map(|i|
            (data[i].high-data[i].low).max((data[i].high-data[i-1].close).abs()).max((data[i].low-data[i-1].close).abs())
        ).collect();
        let mut results = Vec::new();
        let mut atr = trs[..self.0].iter().sum::<f64>() / self.0 as f64;
        results.push(IndicatorResult{name:"NATR".into(), value:atr/data[self.0].close*100.0, signal:SignalDirection::Neutral, metadata:HashMap::new()});
        for i in self.0..trs.len() {
            atr = (atr*(self.0 as f64-1.0)+trs[i]) / self.0 as f64;
            results.push(IndicatorResult{name:"NATR".into(), value:atr/data[i].close*100.0, signal:SignalDirection::Neutral, metadata:HashMap::new()});
        }
        // Pad front
        let mut front = vec![IndicatorResult{name:"NATR".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}; self.0];
        front.extend(results); results = front;
        results.truncate(data.len());
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0+5 }
}

// ─── Chaikin Volatility ───────────────────────────────────

pub struct ChaikinVolatility(pub usize);
impl ChaikinVolatility { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for ChaikinVolatility {
    fn name(&self) -> &'static str { "CHAIKIN_VOL" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let hl: Vec<f64> = data.iter().map(|c| c.high-c.low).collect();
        let ema_hl = ema_arr(&hl, 10);
        let offset = hl.len()-ema_hl.len();
        let mut results = Vec::new();
        for i in 0..hl.len() {
            if i < offset+self.0+1 { results.push(IndicatorResult{name:"CHAIKIN_VOL".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let idx = i-offset;
            let cv = if ema_hl[idx-self.0] != 0.0 { (ema_hl[idx]-ema_hl[idx-self.0])/ema_hl[idx-self.0]*100.0 } else { 0.0 };
            let dir = if cv > 0.0 { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"CHAIKIN_VOL".into(),value:cv,signal:dir,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0+20 }
}

// ─── Ulcer Index ──────────────────────────────────────────

pub struct UlcerIndex(pub usize);
impl UlcerIndex { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for UlcerIndex {
    fn name(&self) -> &'static str { "ULCER" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < self.0-1 { results.push(IndicatorResult{name:"ULCER".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let max_close = closes[i+1-self.0..=i].iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let pct_drawdowns: Vec<f64> = closes[i+1-self.0..=i].iter().map(|c| ((c-max_close)/max_close*100.0).powi(2)).collect();
            let ui = (pct_drawdowns.iter().sum::<f64>() / self.0 as f64).sqrt();
            results.push(IndicatorResult{name:"ULCER".into(),value:ui,signal:SignalDirection::Neutral,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d >= self.0 }
}

// ─── Volatility Ratio ─────────────────────────────────────

pub struct VolatilityRatio(pub usize);
impl VolatilityRatio { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for VolatilityRatio {
    fn name(&self) -> &'static str { "VOL_RATIO" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.0 { results.push(IndicatorResult{name:"VOL_RATIO".into(),value:1.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let cur_range = data[i].high-data[i].low;
            let avg_range: f64 = data[i+1-self.0..=i].iter().map(|c|c.high-c.low).sum::<f64>() / self.0 as f64;
            let vr = if avg_range > 0.0 { cur_range/avg_range } else { 1.0 };
            let dir = if vr > 1.5 { SignalDirection::Bearish } else { SignalDirection::Bullish };
            results.push(IndicatorResult{name:"VOL_RATIO".into(),value:vr,signal:dir,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0+2 }
}

// ─── Keltner Channel ──────────────────────────────────────

pub struct KeltnerChannel {
    pub ema_period: usize,
    pub atr_period: usize,
    pub multiplier: f64,
}
impl KeltnerChannel {
    pub fn new(ema_p: usize, atr_p: usize, mult: f64) -> Self { Self { ema_period: ema_p, atr_period: atr_p, multiplier: mult } }
}
impl Indicator for KeltnerChannel {
    fn name(&self) -> &'static str { "KELTNER" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let ema = ema_arr(&closes, self.ema_period);
        let mut trs: Vec<f64> = (1..data.len()).map(|i|
            (data[i].high-data[i].low).max((data[i].high-data[i-1].close).abs()).max((data[i].low-data[i-1].close).abs())
        ).collect();
        let mut atrs = Vec::new();
        if trs.len() >= self.atr_period {
            let mut atr = trs[..self.atr_period].iter().sum::<f64>() / self.atr_period as f64;
            atrs.push(atr);
            for i in self.atr_period..trs.len() { atr = (atr*(self.atr_period as f64-1.0)+trs[i])/self.atr_period as f64; atrs.push(atr); }
        }
        let offset = closes.len() - atrs.len().min(ema.len());
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < offset { results.push(IndicatorResult{name:"KELTNER".into(),value:closes[i],signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let e_idx = i-offset;
            let a_idx = if e_idx < ema.len().min(atrs.len()) { e_idx } else { ema.len().min(atrs.len())-1 };
            if a_idx >= ema.len() || a_idx >= atrs.len() { results.push(IndicatorResult{name:"KELTNER".into(),value:closes[i],signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let upper = ema[a_idx] + self.multiplier*atrs[a_idx];
            let lower = ema[a_idx] - self.multiplier*atrs[a_idx];
            let dir = if closes[i] > upper { SignalDirection::Overbought } else if closes[i] < lower { SignalDirection::Oversold } else { SignalDirection::Neutral };
            let mut meta = HashMap::new();
            meta.insert("upper".into(), upper); meta.insert("lower".into(), lower); meta.insert("middle".into(), ema[a_idx]);
            results.push(IndicatorResult{name:"KELTNER".into(),value:closes[i],signal:dir,metadata:meta});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.ema_period.max(self.atr_period)+10 }
}
