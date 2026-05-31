//! Momentum indicators: RSI, Stochastic, MACD, CCI, MFI, etc.

use qrsdk_core::types::*;
use qrsdk_core::traits::Indicator;
use std::collections::HashMap;

fn ema(values: &[f64], period: usize) -> Vec<f64> {
    if values.len() < period { return vec![]; }
    let k = 2.0 / (period as f64 + 1.0);
    let mut result = vec![values[..period].iter().sum::<f64>() / period as f64];
    for v in values[period..].iter() {
        result.push((v - result.last().unwrap()) * k + result.last().unwrap());
    }
    result
}

// ─── RSI ──────────────────────────────────────────────────

pub struct RSI(pub usize);

impl RSI {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for RSI {
    fn name(&self) -> &'static str { "RSI" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let mut gains = Vec::new();
        let mut losses = Vec::new();
        for i in 1..closes.len() {
            let diff = closes[i] - closes[i-1];
            gains.push(diff.max(0.0));
            losses.push((-diff).max(0.0));
        }
        let mut results = Vec::new();
        results.push(IndicatorResult {
            name: format!("RSI({})", self.0), value: 50.0,
            signal: SignalDirection::Neutral, metadata: HashMap::new(),
        });
        let mut avg_gain = gains[..self.0].iter().sum::<f64>() / self.0 as f64;
        let mut avg_loss = losses[..self.0].iter().sum::<f64>() / self.0 as f64;
        for i in self.0..gains.len() {
            avg_gain = (avg_gain * (self.0 as f64 - 1.0) + gains[i]) / self.0 as f64;
            avg_loss = (avg_loss * (self.0 as f64 - 1.0) + losses[i]) / self.0 as f64;
            let rs = if avg_loss == 0.0 { 100.0 } else { avg_gain / avg_loss };
            let rsi = 100.0 - 100.0 / (1.0 + rs);
            let direction = if rsi > 70.0 { SignalDirection::Overbought }
                          else if rsi < 30.0 { SignalDirection::Oversold }
                          else if rsi > 50.0 { SignalDirection::Bullish }
                          else { SignalDirection::Bearish };
            results.push(IndicatorResult {
                name: format!("RSI({})", self.0), value: rsi,
                signal: direction, metadata: HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.0 + 5 }
}

// ─── MACD ─────────────────────────────────────────────────

pub struct MACD {
    pub fast: usize, pub slow: usize, pub signal: usize,
}

impl MACD {
    pub fn new(fast: usize, slow: usize, signal: usize) -> Self {
        Self { fast, slow, signal }
    }
}

impl Indicator for MACD {
    fn name(&self) -> &'static str { "MACD" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let ema_fast = ema(&closes, self.fast);
        let ema_slow = ema(&closes, self.slow);
        let offset = closes.len() - ema_slow.len();
        let macd_line: Vec<f64> = ema_fast[offset..].iter().zip(ema_slow.iter()).map(|(f, s)| f - s).collect();
        if macd_line.len() < self.signal { return vec![]; }
        let signal_line = ema(&macd_line, self.signal);
        let mut results = Vec::new();
        for i in 0..macd_line.len() {
            let sig_idx = if i < self.signal - 1 { 0 } else { i + 1 - self.signal };
            let sig = signal_line.get(sig_idx.min(signal_line.len() - 1)).copied().unwrap_or(0.0);
            let hist = macd_line[i] - sig;
            let direction = if hist > 0.0 { SignalDirection::Bullish }
                           else { SignalDirection::Bearish };
            let mut meta = HashMap::new();
            meta.insert("signal".into(), sig);
            meta.insert("histogram".into(), hist);
            results.push(IndicatorResult {
                name: "MACD".into(), value: macd_line[i],
                signal: direction, metadata: meta,
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.slow + self.signal + 5 }
}

// ─── Stochastic ───────────────────────────────────────────

pub struct Stochastic(pub usize);

impl Stochastic {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for Stochastic {
    fn name(&self) -> &'static str { "STOCH" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.0 - 1 {
                results.push(IndicatorResult {
                    name: "STOCH".into(), value: 50.0,
                    signal: SignalDirection::Neutral, metadata: HashMap::new(),
                });
                continue;
            }
            let high_max = data[i+1-self.0..=i].iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
            let low_min = data[i+1-self.0..=i].iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
            let k = if high_max != low_min { (data[i].close - low_min) / (high_max - low_min) * 100.0 } else { 50.0 };
            let direction = if k > 80.0 { SignalDirection::Overbought }
                          else if k < 20.0 { SignalDirection::Oversold }
                          else { SignalDirection::Neutral };
            results.push(IndicatorResult {
                name: "STOCH".into(), value: k,
                signal: direction, metadata: HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= self.0 }
}

// ─── CCI ──────────────────────────────────────────────────

pub struct CCI(pub usize);

impl CCI {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for CCI {
    fn name(&self) -> &'static str { "CCI" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.0 - 1 {
                results.push(IndicatorResult {
                    name: format!("CCI({})", self.0), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: HashMap::new(),
                });
                continue;
            }
            let tps: Vec<f64> = data[i+1-self.0..=i].iter().map(|c| (c.high + c.low + c.close) / 3.0).collect();
            let mean = tps.iter().sum::<f64>() / self.0 as f64;
            let mad = tps.iter().map(|t| (t - mean).abs()).sum::<f64>() / self.0 as f64;
            let cci = if mad > 0.0 { (tps.last().unwrap() - mean) / (0.015 * mad) } else { 0.0 };
            let direction = if cci > 100.0 { SignalDirection::Bullish }
                          else if cci < -100.0 { SignalDirection::Bearish }
                          else { SignalDirection::Neutral };
            results.push(IndicatorResult {
                name: format!("CCI({})", self.0), value: cci,
                signal: direction, metadata: HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= self.0 }
}
