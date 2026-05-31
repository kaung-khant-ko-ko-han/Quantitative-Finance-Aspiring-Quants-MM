//! Institutional indicators: Volume Profile, FVG, Order Block, Premium/Discount.

use qrsdk_core::types::*;
use qrsdk_core::traits::Indicator;
use std::collections::HashMap;

// ─── Volume Profile ───────────────────────────────────────

pub struct VolumeProfile(pub usize);

impl VolumeProfile {
    pub fn new(levels: usize) -> Self { Self(levels) }
}

impl Indicator for VolumeProfile {
    fn name(&self) -> &'static str { "VOLUME_PROFILE" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.is_empty() { return vec![]; }
        let high = data.iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
        let low = data.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
        let step = (high - low) / self.0 as f64;
        let mut levels = vec![0.0_f64; self.0];

        for c in data {
            let mid = (c.high + c.low) / 2.0;
            let idx = if step > 0.0 { ((mid - low) / step).min((self.0 - 1) as f64) as usize } else { 0 };
            levels[idx] += c.volume;
        }

        let max_vol = levels.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let poc_idx = levels.iter().enumerate().max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|(i,_)| i).unwrap_or(0);
        let poc_price = low + step * (poc_idx as f64 + 0.5);

        let mut meta = HashMap::new();
        meta.insert("poc".into(), poc_price);
        meta.insert("high".into(), high);
        meta.insert("low".into(), low);
        meta.insert("max_volume".into(), max_vol);

        let current = data.last().unwrap().close;
        let direction = if current > poc_price { SignalDirection::Bullish }
                       else { SignalDirection::Bearish };

        vec![IndicatorResult {
            name: "VOLUME_PROFILE".into(), value: poc_price,
            signal: direction, metadata: meta,
        }]
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len > 0 }
}

// ─── Fair Value Gap ───────────────────────────────────────

pub struct FairValueGap;

impl FairValueGap {
    pub fn new() -> Self { Self }
}

impl Indicator for FairValueGap {
    fn name(&self) -> &'static str { "FVG" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.len() < 3 { return vec![]; }
        let mut results = Vec::new();
        for i in 1..data.len() - 1 {
            let prev = &data[i-1];
            
            let next = &data[i+1];

            // Bullish FVG: prev.high < next.low
            if prev.high < next.low {
                let gap_upper = next.low;
                let gap_lower = prev.high;
                let mut meta = HashMap::new();
                meta.insert("gap_upper".into(), gap_upper);
                meta.insert("gap_lower".into(), gap_lower);
                results.push(IndicatorResult {
                    name: "FVG".into(), value: gap_upper - gap_lower,
                    signal: SignalDirection::Bullish, metadata: meta,
                });
            }

            // Bearish FVG: prev.low > next.high
            if prev.low > next.high {
                let gap_upper = prev.low;
                let gap_lower = next.high;
                let mut meta = HashMap::new();
                meta.insert("gap_upper".into(), gap_upper);
                meta.insert("gap_lower".into(), gap_lower);
                results.push(IndicatorResult {
                    name: "FVG".into(), value: gap_upper - gap_lower,
                    signal: SignalDirection::Bearish, metadata: meta,
                });
            }
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= 3 }
}

// ─── Order Block ──────────────────────────────────────────

pub struct OrderBlock;

impl OrderBlock {
    pub fn new() -> Self { Self }
}

impl Indicator for OrderBlock {
    fn name(&self) -> &'static str { "ORDER_BLOCK" }

    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.len() < 5 { return vec![]; }
        let mut results = Vec::new();
        for i in 2..data.len() - 2 {
            let prev = &data[i-1];
            let curr = &data[i];

            // Bullish OB: bull candle after bear candle
            if curr.close > curr.open && prev.close < prev.open {
                let body_ratio = (curr.close - curr.open).abs() / (curr.high - curr.low).max(0.0001);
                if body_ratio > 0.5 {
                    let mut meta = HashMap::new();
                    meta.insert("ob_high".into(), prev.open.max(prev.close));
                    meta.insert("ob_low".into(), prev.open.min(prev.close));
                    meta.insert("strength".into(), body_ratio);
                    results.push(IndicatorResult {
                        name: "OB".into(), value: body_ratio * 100.0,
                        signal: SignalDirection::Bullish, metadata: meta,
                    });
                }
            }

            // Bearish OB: bear candle after bull candle
            if curr.close < curr.open && prev.close > prev.open {
                let body_ratio = (curr.close - curr.open).abs() / (curr.high - curr.low).max(0.0001);
                if body_ratio > 0.5 {
                    let mut meta = HashMap::new();
                    meta.insert("ob_high".into(), prev.open.max(prev.close));
                    meta.insert("ob_low".into(), prev.open.min(prev.close));
                    meta.insert("strength".into(), body_ratio);
                    results.push(IndicatorResult {
                        name: "OB".into(), value: body_ratio * 100.0,
                        signal: SignalDirection::Bearish, metadata: meta,
                    });
                }
            }
        }
        results
    }

    fn is_ready(&self, data_len: usize) -> bool { data_len >= 5 }
}
