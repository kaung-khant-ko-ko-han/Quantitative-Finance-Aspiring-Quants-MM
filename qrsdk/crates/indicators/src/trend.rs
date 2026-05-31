//! Trend indicators: SMA, EMA, WMA, HMA, Ichimoku, SuperTrend, VWAP, etc.

use qrsdk_core::types::*;
use qrsdk_core::traits::Indicator;

// ─── SMA ──────────────────────────────────────────────────

pub struct SMA(pub usize);

impl SMA {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for SMA {
    fn name(&self) -> &'static str { "SMA" }
    
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let mut results = Vec::with_capacity(closes.len());
        for i in 0..closes.len() {
            if i < self.0 - 1 {
                results.push(IndicatorResult {
                    name: format!("SMA({})", self.0), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: std::collections::HashMap::new(),
                });
                continue;
            }
            let sum: f64 = closes[i + 1 - self.0..=i].iter().sum();
            let sma = sum / self.0 as f64;
            let direction = if closes[i] > sma { SignalDirection::Bullish }
                           else if closes[i] < sma { SignalDirection::Bearish }
                           else { SignalDirection::Neutral };
            results.push(IndicatorResult {
                name: format!("SMA({})", self.0), value: sma,
                signal: direction, metadata: std::collections::HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= self.0 }
}

// ─── EMA ──────────────────────────────────────────────────

pub struct EMA(pub usize);

impl EMA {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for EMA {
    fn name(&self) -> &'static str { "EMA" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let k = 2.0 / (self.0 as f64 + 1.0);
        let mut results = Vec::with_capacity(closes.len());
        let mut ema: f64 = closes[..self.0].iter().sum::<f64>() / self.0 as f64;

        for i in 0..closes.len() {
            if i < self.0 - 1 {
                results.push(IndicatorResult {
                    name: format!("EMA({})", self.0), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: std::collections::HashMap::new(),
                });
                continue;
            }
            if i >= self.0 {
                ema = (closes[i] - ema) * k + ema;
            }
            let direction = if closes[i] > ema { SignalDirection::Bullish }
                           else if closes[i] < ema { SignalDirection::Bearish }
                           else { SignalDirection::Neutral };
            results.push(IndicatorResult {
                name: format!("EMA({})", self.0), value: ema,
                signal: direction, metadata: std::collections::HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= self.0 }
}

// ─── WMA ──────────────────────────────────────────────────

pub struct WMA(pub usize);

impl WMA {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for WMA {
    fn name(&self) -> &'static str { "WMA" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c| c.close).collect();
        let mut results = Vec::new();
        let weight_sum = self.0 * (self.0 + 1) / 2;

        for i in 0..closes.len() {
            if i < self.0 - 1 {
                results.push(IndicatorResult {
                    name: format!("WMA({})", self.0), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: std::collections::HashMap::new(),
                });
                continue;
            }
            let mut sum = 0.0;
            for j in 0..self.0 {
                sum += closes[i - j] * (self.0 - j) as f64;
            }
            let wma = sum / weight_sum as f64;
            let direction = if closes[i] > wma { SignalDirection::Bullish }
                           else { SignalDirection::Bearish };
            results.push(IndicatorResult {
                name: format!("WMA({})", self.0), value: wma,
                signal: direction, metadata: std::collections::HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= self.0 }
}

// ─── VWAP ─────────────────────────────────────────────────

pub struct VWAP;

impl VWAP {
    pub fn new() -> Self { Self }
}

impl Indicator for VWAP {
    fn name(&self) -> &'static str { "VWAP" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.is_empty() { return vec![]; }
        let mut cum_vol = 0.0;
        let mut cum_vp = 0.0;
        let mut results = Vec::new();

        for c in data {
            let tp = (c.high + c.low + c.close) / 3.0;
            cum_vol += c.volume;
            cum_vp += tp * c.volume;
            let vwap = cum_vp / cum_vol;
            let direction = if c.close > vwap { SignalDirection::Bullish }
                           else { SignalDirection::Bearish };
            results.push(IndicatorResult {
                name: "VWAP".into(), value: vwap,
                signal: direction, metadata: std::collections::HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > 0 }
}

// ─── Ichimoku Cloud ───────────────────────────────────────

pub struct Ichimoku {
    pub conversion: usize,   // 9
    pub base: usize,         // 26
    pub span_b: usize,       // 52
    pub displacement: usize, // 26
}

impl Ichimoku {
    pub fn new() -> Self {
        Self { conversion: 9, base: 26, span_b: 52, displacement: 26 }
    }
}

impl Indicator for Ichimoku {
    fn name(&self) -> &'static str { "ICHIMOKU" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.span_b - 1 {
                results.push(IndicatorResult {
                    name: "ICHIMOKU".into(), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: std::collections::HashMap::new(),
                });
                continue;
            }
            // Tenkan-sen (Conversion Line)
            let conv_high = data[i + 1 - self.conversion..=i].iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
            let conv_low = data[i + 1 - self.conversion..=i].iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
            let tenkan = (conv_high + conv_low) / 2.0;

            // Kijun-sen (Base Line)
            let base_high = data[i + 1 - self.base..=i].iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
            let base_low = data[i + 1 - self.base..=i].iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
            let kijun = (base_high + base_low) / 2.0;

            let direction = if tenkan > kijun { SignalDirection::Bullish }
                           else { SignalDirection::Bearish };

            let mut meta = std::collections::HashMap::new();
            meta.insert("tenkan".into(), tenkan);
            meta.insert("kijun".into(), kijun);

            results.push(IndicatorResult {
                name: "ICHIMOKU".into(), value: tenkan - kijun,
                signal: direction, metadata: meta,
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= self.span_b }
}

// ─── SuperTrend ───────────────────────────────────────────

pub struct SuperTrend {
    pub atr_period: usize,
    pub multiplier: f64,
}

impl SuperTrend {
    pub fn new(atr_period: usize, multiplier: f64) -> Self {
        Self { atr_period, multiplier }
    }
}

impl Indicator for SuperTrend {
    fn name(&self) -> &'static str { "SUPERTREND" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }

        // ATR computation
        let mut trs = Vec::new();
        for i in 1..data.len() {
            let hl = data[i].high - data[i].low;
            let hc = (data[i].high - data[i-1].close).abs();
            let lc = (data[i].low - data[i-1].close).abs();
            trs.push(hl.max(hc).max(lc));
        }

        let mut results = Vec::new();
        let _prev_close = 0.0;
        let mut prev_atr = 0.0;
        let mut prev_upper = 0.0;
        let mut prev_lower = 0.0;
        let mut trend_up = true;

        for i in 0..data.len() {
            if i < self.atr_period + 1 {
                results.push(IndicatorResult {
                    name: "SUPERTREND".into(), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: std::collections::HashMap::new(),
                });
                if i == self.atr_period {
                    prev_atr = trs[..self.atr_period].iter().sum::<f64>() / self.atr_period as f64;
                    let hl = data[i].high + data[i].low;
                    prev_upper = hl / 2.0 + self.multiplier * prev_atr;
                    prev_lower = hl / 2.0 - self.multiplier * prev_atr;
                }
                continue;
            }
            let atr = (prev_atr * (self.atr_period as f64 - 1.0) + trs[i-1]) / self.atr_period as f64;
            let hl_avg = (data[i].high + data[i].low) / 2.0;
            let upper = hl_avg + self.multiplier * atr;
            let lower = hl_avg - self.multiplier * atr;

            if data[i].close <= prev_upper { trend_up = false; }
            else if data[i].close >= prev_lower { trend_up = true; }

            let direction = if trend_up { SignalDirection::Bullish } else { SignalDirection::Bearish };
            let st_value = if trend_up { prev_lower } else { prev_upper };

            results.push(IndicatorResult {
                name: "SUPERTREND".into(), value: st_value,
                signal: direction, metadata: std::collections::HashMap::new(),
            });

            prev_atr = atr;
            prev_upper = upper;
            prev_lower = lower;
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > self.atr_period + 5 }
}

// ─── Donchian Channel ─────────────────────────────────────

pub struct Donchian(pub usize);

impl Donchian {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for Donchian {
    fn name(&self) -> &'static str { "DONCHIAN" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.0 - 1 {
                results.push(IndicatorResult {
                    name: "DONCHIAN".into(), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: std::collections::HashMap::new(),
                });
                continue;
            }
            let upper = data[i+1-self.0..=i].iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
            let lower = data[i+1-self.0..=i].iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
            let mid = (upper + lower) / 2.0;
            let direction = if data[i].close > mid { SignalDirection::Bullish }
                           else if data[i].close < mid { SignalDirection::Bearish }
                           else { SignalDirection::Neutral };
            let mut meta = std::collections::HashMap::new();
            meta.insert("upper".into(), upper);
            meta.insert("lower".into(), lower);
            results.push(IndicatorResult {
                name: "DONCHIAN".into(), value: mid,
                signal: direction, metadata: meta,
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= self.0 }
}

// ─── Parabolic SAR ────────────────────────────────────────

pub struct ParabolicSAR {
    pub acceleration: f64,
    pub max_acceleration: f64,
}

impl ParabolicSAR {
    pub fn new() -> Self { Self { acceleration: 0.02, max_acceleration: 0.20 } }
}

impl Indicator for ParabolicSAR {
    fn name(&self) -> &'static str { "PSAR" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.len() < 3 { return vec![]; }
        let mut results = Vec::new();
        let mut psar = data[0].low;
        let mut af = self.acceleration;
        let mut is_up = true;
        let mut ep = data[0].high;

        for i in 0..data.len() {
            if i == 0 {
                results.push(IndicatorResult {
                    name: "PSAR".into(), value: psar,
                    signal: SignalDirection::Neutral, metadata: std::collections::HashMap::new(),
                });
                continue;
            }
            let prev_psar = psar;
            if is_up {
                if data[i].high > ep { ep = data[i].high; af = (af + self.acceleration).min(self.max_acceleration); }
                psar = prev_psar + af * (ep - prev_psar);
                if data[i].low < psar { is_up = false; psar = ep; af = self.acceleration; ep = data[i].low; }
            } else {
                if data[i].low < ep { ep = data[i].low; af = (af + self.acceleration).min(self.max_acceleration); }
                psar = prev_psar + af * (ep - prev_psar);
                if data[i].high > psar { is_up = true; psar = ep; af = self.acceleration; ep = data[i].high; }
            }
            let direction = if is_up { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult {
                name: "PSAR".into(), value: psar,
                signal: direction, metadata: std::collections::HashMap::new(),
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= 3 }
}

// ─── Aroon ────────────────────────────────────────────────

pub struct Aroon(pub usize);

impl Aroon {
    pub fn new(period: usize) -> Self { Self(period) }
}

impl Indicator for Aroon {
    fn name(&self) -> &'static str { "AROON" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.0 - 1 {
                results.push(IndicatorResult {
                    name: "AROON".into(), value: 0.0,
                    signal: SignalDirection::Neutral, metadata: std::collections::HashMap::new(),
                });
                continue;
            }
            let window = &data[i+1-self.0..=i];
            let max_high_idx = window.iter().enumerate().max_by(|a, b| a.1.high.partial_cmp(&b.1.high).unwrap()).map(|(idx,_)| idx).unwrap_or(0);
            let min_low_idx = window.iter().enumerate().min_by(|a, b| a.1.low.partial_cmp(&b.1.low).unwrap()).map(|(idx,_)| idx).unwrap_or(0);
            let aroon_up = ((self.0 - 1 - max_high_idx) as f64 / self.0 as f64) * 100.0;
            let aroon_down = ((self.0 - 1 - min_low_idx) as f64 / self.0 as f64) * 100.0;
            let direction = if aroon_up > aroon_down { SignalDirection::Bullish }
                           else { SignalDirection::Bearish };
            let mut meta = std::collections::HashMap::new();
            meta.insert("aroon_up".into(), aroon_up);
            meta.insert("aroon_down".into(), aroon_down);
            results.push(IndicatorResult {
                name: "AROON".into(), value: aroon_up - aroon_down,
                signal: direction, metadata: meta,
            });
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= self.0 }
}
