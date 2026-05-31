//! Advanced trend indicators: HMA, DEMA, TEMA, KAMA, SMMA, ZLEMA, GMMA, Linear Regression

use qrsdk_core::types::*;
use qrsdk_core::traits::Indicator;
use std::collections::HashMap;

// Helper: EMA
fn ema_arr(values: &[f64], period: usize) -> Vec<f64> {
    if values.len() < period { return vec![]; }
    let k = 2.0 / (period as f64 + 1.0);
    let mut result = vec![values[..period].iter().sum::<f64>() / period as f64];
    for v in &values[period..] {
        result.push((v - result.last().unwrap()) * k + result.last().unwrap());
    }
    result
}

// Helper: SMA
fn sma_arr(values: &[f64], period: usize) -> Vec<f64> {
    if values.len() < period { return vec![]; }
    values.windows(period).map(|w| w.iter().sum::<f64>() / period as f64).collect()
}

// ─── HMA (Hull Moving Average) ────────────────────────────

pub struct HMA(pub usize);

impl HMA {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for HMA {
    fn name(&self) -> &'static str { "HMA" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let half = self.0 / 2;
        let sqrt = (self.0 as f64).sqrt() as usize;

        let wma_half: Vec<f64> = closes.windows(half)
            .map(|w| w.iter().enumerate().map(|(i, v)| v * (i + 1) as f64).sum::<f64>() / (half * (half + 1) / 2) as f64)
            .collect();
        let wma_full: Vec<f64> = closes.windows(self.0)
            .map(|w| w.iter().enumerate().map(|(i, v)| v * (i + 1) as f64).sum::<f64>() / (self.0 * (self.0 + 1) / 2) as f64)
            .collect();

        let diff: Vec<f64> = wma_half.iter().zip(wma_full.iter()).map(|(a, b)| 2.0 * a - b).collect();
        let hma: Vec<f64> = diff.windows(sqrt)
            .map(|w| w.iter().enumerate().map(|(i, v)| v * (i + 1) as f64).sum::<f64>() / (sqrt * (sqrt + 1) / 2) as f64)
            .collect();

        let offset = closes.len() - hma.len();
        let mut results = Vec::with_capacity(closes.len());
        for i in 0..closes.len() {
            let idx = i.checked_sub(offset).unwrap_or(0);
            let val = if idx < hma.len() { hma[idx] } else { 0.0 };
            let dir = if val > 0.0 && closes[i] > val { SignalDirection::Bullish }
                     else if val > 0.0 && closes[i] < val { SignalDirection::Bearish }
                     else { SignalDirection::Neutral };
            results.push(IndicatorResult {
                name: format!("HMA({})", self.0), value: val,
                signal: dir, metadata: HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.0 * 2 }
}

// ─── DEMA (Double EMA) ────────────────────────────────────

pub struct DEMA(pub usize);

impl DEMA {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for DEMA {
    fn name(&self) -> &'static str { "DEMA" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let ema1 = ema_arr(&closes, self.0);
        let ema2 = ema_arr(&ema1, self.0);
        let offset = closes.len() - ema2.len();
        let mut results = Vec::new();
        for i in 0..closes.len() {
            let idx = i.checked_sub(offset).unwrap_or(0).min(ema2.len().saturating_sub(1));
            let val = if i >= offset + self.0 { 2.0 * ema1[i - offset] - ema2[idx] } else { 0.0 };
            let dir = if val > 0.0 && closes[i] > val { SignalDirection::Bullish }
                     else if val > 0.0 && closes[i] < val { SignalDirection::Bearish }
                     else { SignalDirection::Neutral };
            results.push(IndicatorResult {
                name: format!("DEMA({})", self.0), value: val,
                signal: dir, metadata: HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.0 * 3 }
}

// ─── ZLEMA (Zero-Lag EMA) ─────────────────────────────────

pub struct ZLEMA(pub usize);

impl ZLEMA {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for ZLEMA {
    fn name(&self) -> &'static str { "ZLEMA" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let lag = (self.0 - 1) / 2;
        let mut zlema_data: Vec<f64> = Vec::new();
        for i in 0..closes.len() {
            if i < lag { zlema_data.push(closes[i]); continue; }
            zlema_data.push(2.0 * closes[i] - closes[i - lag]);
        }
        let result = ema_arr(&zlema_data, self.0);
        let offset = closes.len() - result.len();
        let mut results = Vec::new();
        for i in 0..closes.len() {
            let val = if i >= offset { result[i - offset] } else { 0.0 };
            let dir = if val > 0.0 && closes[i] > val { SignalDirection::Bullish }
                     else if val > 0.0 && closes[i] < val { SignalDirection::Bearish }
                     else { SignalDirection::Neutral };
            results.push(IndicatorResult {
                name: format!("ZLEMA({})", self.0), value: val,
                signal: dir, metadata: HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.0 * 2 }
}

// ─── KAMA (Kaufman Adaptive MA) ───────────────────────────

pub struct KAMA(pub usize);

impl KAMA {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for KAMA {
    fn name(&self) -> &'static str { "KAMA" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let fast = 2.0 / (2.0 + 1.0);
        let slow = 2.0 / (30.0 + 1.0);
        let mut results = Vec::new();
        results.push(IndicatorResult { name: "KAMA".into(), value: closes[0], signal: SignalDirection::Neutral, metadata: HashMap::new() });

        let mut kama = closes[0];
        for i in 1..closes.len() {
            if i < self.0 {
                results.push(IndicatorResult { name: "KAMA".into(), value: kama, signal: SignalDirection::Neutral, metadata: HashMap::new() });
                continue;
            }
            let change = (closes[i] - closes[i - self.0]).abs();
            let volatility: f64 = (i + 1 - self.0..=i).map(|j| (closes[j] - closes[j-1]).abs()).sum();
            let er = if volatility > 0.0 { change / volatility } else { 0.0 };
            let sc = (er * (fast - slow) + slow).powi(2);
            kama += sc * (closes[i] - kama);
            let dir = if closes[i] > kama { SignalDirection::Bullish }
                     else if closes[i] < kama { SignalDirection::Bearish }
                     else { SignalDirection::Neutral };
            results.push(IndicatorResult {
                name: "KAMA".into(), value: kama,
                signal: dir, metadata: HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.0 + 10 }
}

// ─── GMMA (Guppy MMA) ─────────────────────────────────────

pub struct GMMA;

impl GMMA {
    pub fn new() -> Self { Self }
}

impl Indicator for GMMA {
    fn name(&self) -> &'static str { "GMMA" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let short_periods = [3, 5, 8, 10, 12, 15];
        let long_periods = [30, 35, 40, 45, 50, 60];
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < 60 {
                results.push(IndicatorResult { name: "GMMA".into(), value: 0.0, signal: SignalDirection::Neutral, metadata: HashMap::new() });
                continue;
            }
            let short_emas: Vec<f64> = short_periods.iter().map(|p| {
                let subset = &closes[i+1-*p..=i];
                let k = 2.0 / (*p as f64 + 1.0);
                let mut ema = subset[..*p].iter().sum::<f64>() / *p as f64;
                for j in *p..subset.len() { ema = (subset[j] - ema) * k + ema; }
                ema
            }).collect();
            let long_emas: Vec<f64> = long_periods.iter().map(|p| {
                let subset = &closes[i+1-*p..=i];
                let k = 2.0 / (*p as f64 + 1.0);
                let mut ema = subset[..*p].iter().sum::<f64>() / *p as f64;
                for j in *p..subset.len() { ema = (subset[j] - ema) * k + ema; }
                ema
            }).collect();

            let short_expanded = short_emas.last().unwrap() > short_emas.first().unwrap();
            let long_expanded = long_emas.last().unwrap() > long_emas.first().unwrap();
            let direction = if short_expanded && long_expanded { SignalDirection::Bullish }
                          else if !short_expanded && !long_expanded { SignalDirection::Bearish }
                          else { SignalDirection::Neutral };

            let mut meta = HashMap::new();
            meta.insert("short_count".into(), short_emas.len() as f64);
            meta.insert("long_count".into(), long_emas.len() as f64);
            results.push(IndicatorResult {
                name: "GMMA".into(), value: short_emas.last().unwrap() - long_emas.last().unwrap(),
                signal: direction, metadata: meta,
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= 60 }
}

// ─── Linear Regression ────────────────────────────────────

pub struct LinearRegression(pub usize);

impl LinearRegression {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for LinearRegression {
    fn name(&self) -> &'static str { "LR" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < self.0 - 1 {
                results.push(IndicatorResult { name: "LR".into(), value: 0.0, signal: SignalDirection::Neutral, metadata: HashMap::new() });
                continue;
            }
            let window: Vec<f64> = closes[i+1-self.0..=i].iter().copied().collect();
            let n = window.len() as f64;
            let sum_x: f64 = (0..self.0).map(|x| x as f64).sum();
            let sum_y: f64 = window.iter().sum();
            let sum_xy: f64 = window.iter().enumerate().map(|(x, y)| x as f64 * y).sum();
            let sum_x2: f64 = (0..self.0).map(|x| (x as f64).powi(2)).sum();
            let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_x2 - sum_x.powi(2));
            let intercept = (sum_y - slope * sum_x) / n;
            let lr_value = intercept + slope * (self.0 - 1) as f64;

            let r_num = n * sum_xy - sum_x * sum_y;
            let r_den = ((n * sum_x2 - sum_x.powi(2)) * (n * window.iter().map(|y| y.powi(2)).sum::<f64>() - sum_y.powi(2))).sqrt();
            let r_squared = if r_den != 0.0 { (r_num / r_den).powi(2) } else { 0.0 };

            let mut meta = HashMap::new();
            meta.insert("slope".into(), slope);
            meta.insert("r_squared".into(), r_squared);
            meta.insert("intercept".into(), intercept);

            let direction = if slope > 0.0 { SignalDirection::Bullish }
                          else if slope < 0.0 { SignalDirection::Bearish }
                          else { SignalDirection::Neutral };
            results.push(IndicatorResult {
                name: "LR".into(), value: lr_value,
                signal: direction, metadata: meta,
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= self.0 }
}
