//! Advanced momentum: StochRSI, Williams %R, TSI, MFI, Force Index, ROC, TRIX, KST, Ultimate Oscillator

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

// ─── Stochastic RSI ───────────────────────────────────────

pub struct StochRSI(pub usize);

impl StochRSI { pub fn new(p: usize) -> Self { Self(p) } }

impl Indicator for StochRSI {
    fn name(&self) -> &'static str { "STOCHRSI" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) || data.len() < self.0 + 5 { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let mut gains = Vec::new(); let mut losses = Vec::new();
        for i in 1..closes.len() { let d = closes[i]-closes[i-1]; gains.push(d.max(0.0)); losses.push((-d).max(0.0)); }
        let mut rsi_vals = Vec::new();
        let mut ag = gains[..self.0].iter().sum::<f64>() / self.0 as f64;
        let mut al = losses[..self.0].iter().sum::<f64>() / self.0 as f64;
        for i in self.0..gains.len() {
            ag = (ag*(self.0 as f64-1.0)+gains[i]) / self.0 as f64;
            al = (al*(self.0 as f64-1.0)+losses[i]) / self.0 as f64;
            rsi_vals.push(if al == 0.0 { 100.0 } else { 100.0 - 100.0/(1.0+ag/al) });
        }
        let mut results = Vec::new(); results.push(IndicatorResult { name:"STOCHRSI".into(), value:0.5, signal:SignalDirection::Neutral, metadata:HashMap::new() });
        for i in 0..rsi_vals.len() {
            if i < self.0-1 { results.push(IndicatorResult { name:"STOCHRSI".into(), value:0.5, signal:SignalDirection::Neutral, metadata:HashMap::new() }); continue; }
            let window = &rsi_vals[i+1-self.0..=i];
            let mn = window.iter().cloned().fold(f64::INFINITY, f64::min);
            let mx = window.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let stoch = if mx != mn { (rsi_vals[i]-mn)/(mx-mn) } else { 0.5 };
            let dir = if stoch > 0.8 { SignalDirection::Overbought } else if stoch < 0.2 { SignalDirection::Oversold } else if stoch > 0.5 { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult { name:"STOCHRSI".into(), value:stoch*100.0, signal:dir, metadata:HashMap::new() });
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0*2+5 }
}

// ─── Williams %R ──────────────────────────────────────────

pub struct WilliamsPR(pub usize);
impl WilliamsPR { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for WilliamsPR {
    fn name(&self) -> &'static str { "WILLIAMS_R" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.0-1 { results.push(IndicatorResult{name:"WILLIAMS_R".into(), value:-50.0, signal:SignalDirection::Neutral, metadata:HashMap::new()}); continue; }
            let hh = data[i+1-self.0..=i].iter().map(|c|c.high).fold(f64::NEG_INFINITY, f64::max);
            let ll = data[i+1-self.0..=i].iter().map(|c|c.low).fold(f64::INFINITY, f64::min);
            let wr = if hh != ll { -100.0*(hh-data[i].close)/(hh-ll) } else { -50.0 };
            let dir = if wr > -20.0 { SignalDirection::Overbought } else if wr < -80.0 { SignalDirection::Oversold } else { SignalDirection::Neutral };
            results.push(IndicatorResult{name:"WILLIAMS_R".into(), value:wr, signal:dir, metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d >= self.0 }
}

// ─── MFI (Money Flow Index) ───────────────────────────────

pub struct MFI(pub usize);
impl MFI { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for MFI {
    fn name(&self) -> &'static str { "MFI" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new(); results.push(IndicatorResult{name:"MFI".into(), value:50.0, signal:SignalDirection::Neutral, metadata:HashMap::new()});
        for i in 1..data.len() {
            if i < self.0 { results.push(IndicatorResult{name:"MFI".into(), value:50.0, signal:SignalDirection::Neutral, metadata:HashMap::new()}); continue; }
            let tp = |c: &OHLCV| (c.high+c.low+c.close)/3.0;
            let positive: f64 = (i+1-self.0..=i).filter_map(|j| if j>0 && tp(&data[j])>tp(&data[j-1]) { Some(tp(&data[j])*data[j].volume) } else { None }).sum();
            let negative: f64 = (i+1-self.0..=i).filter_map(|j| if j>0 && tp(&data[j])<tp(&data[j-1]) { Some(tp(&data[j])*data[j].volume) } else { None }).sum();
            let mfr = if negative != 0.0 { positive/negative } else { 100.0 };
            let mfi = 100.0 - 100.0/(1.0+mfr);
            let dir = if mfi > 80.0 { SignalDirection::Overbought } else if mfi < 20.0 { SignalDirection::Oversold } else if mfi > 50.0 { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"MFI".into(), value:mfi, signal:dir, metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0+5 }
}

// ─── ROC (Rate of Change) ─────────────────────────────────

pub struct ROC(pub usize);
impl ROC { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for ROC {
    fn name(&self) -> &'static str { "ROC" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < self.0 { results.push(IndicatorResult{name:"ROC".into(), value:0.0, signal:SignalDirection::Neutral, metadata:HashMap::new()}); continue; }
            let roc = (closes[i]-closes[i-self.0])/closes[i-self.0]*100.0;
            let dir = if roc > 0.0 { SignalDirection::Bullish } else if roc < 0.0 { SignalDirection::Bearish } else { SignalDirection::Neutral };
            results.push(IndicatorResult{name:"ROC".into(), value:roc, signal:dir, metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0+2 }
}

// ─── TRIX ─────────────────────────────────────────────────

pub struct TRIX(pub usize);
impl TRIX { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for TRIX {
    fn name(&self) -> &'static str { "TRIX" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let e1 = ema_arr(&closes, self.0); if e1.len() < self.0 { return vec![]; }
        let e2 = ema_arr(&e1, self.0); if e2.len() < self.0 { return vec![]; }
        let e3 = ema_arr(&e2, self.0);
        let offset = closes.len()-e3.len();
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < offset+1 { results.push(IndicatorResult{name:"TRIX".into(), value:0.0, signal:SignalDirection::Neutral, metadata:HashMap::new()}); continue; }
            let idx = i-offset;
            let trix = if e3[idx-1] != 0.0 { (e3[idx]-e3[idx-1])/e3[idx-1]*100.0 } else { 0.0 };
            let dir = if trix > 0.0 { SignalDirection::Bullish } else if trix < 0.0 { SignalDirection::Bearish } else { SignalDirection::Neutral };
            results.push(IndicatorResult{name:"TRIX".into(), value:trix, signal:dir, metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0*4 }
}

// ─── Ultimate Oscillator ──────────────────────────────────

pub struct UltimateOscillator;
impl UltimateOscillator { pub fn new() -> Self { Self } }
impl Indicator for UltimateOscillator {
    fn name(&self) -> &'static str { "UO" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.len() < 30 { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < 28 { results.push(IndicatorResult{name:"UO".into(), value:50.0, signal:SignalDirection::Neutral, metadata:HashMap::new()}); continue; }
            let bp = |j: usize| data[j].close - data[j].high.min(data[j].low).min(data[j-1].close);
            let tr = |j: usize| (data[j].high-data[j].low).max((data[j].high-data[j-1].close).abs()).max((data[j].low-data[j-1].close).abs());
            let avg = |p: usize| -> f64 {
                let (s1, s2): (f64, f64) = (i+1-p..=i).map(|j| (bp(j), tr(j))).fold((0.0, 0.0), |(a,b),(x,y)| (a+x, b+y));
                if s2 != 0.0 { s1/s2 } else { 0.5 }
            };
            let uo = 100.0*(4.0*avg(7)+2.0*avg(14)+avg(28))/(4.0+2.0+1.0);
            let dir = if uo > 70.0 { SignalDirection::Overbought } else if uo < 30.0 { SignalDirection::Oversold } else if uo > 50.0 { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"UO".into(), value:uo, signal:dir, metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d >= 30 }
}

// ─── KST (Know Sure Thing) ────────────────────────────────

pub struct KST;
impl KST { pub fn new() -> Self { Self } }
impl Indicator for KST {
    fn name(&self) -> &'static str { "KST" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.len() < 110 { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let roc = |p: usize| -> Vec<f64> { closes.windows(p+1).map(|w| (w[p]-w[0])/w[0]*100.0).collect() };
        let r1 = ema_arr(&roc(10), 10); let r2 = ema_arr(&roc(15), 10);
        let r3 = ema_arr(&roc(20), 10); let r4 = ema_arr(&roc(30), 15);
        let min_len = r1.len().min(r2.len()).min(r3.len()).min(r4.len());
        let offset = closes.len()-min_len;
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < offset { results.push(IndicatorResult{name:"KST".into(), value:0.0, signal:SignalDirection::Neutral, metadata:HashMap::new()}); continue; }
            let idx = i-offset;
            let kst = r1[idx]*1.0 + r2[idx]*2.0 + r3[idx]*3.0 + r4[idx]*4.0;
            let dir = if kst > 0.0 { SignalDirection::Bullish } else if kst < 0.0 { SignalDirection::Bearish } else { SignalDirection::Neutral };
            results.push(IndicatorResult{name:"KST".into(), value:kst, signal:dir, metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d >= 110 }
}
