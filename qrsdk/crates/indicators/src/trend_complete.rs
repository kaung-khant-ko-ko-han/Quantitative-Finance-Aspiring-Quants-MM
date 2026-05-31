//! Complete remaining trend/strenth/momentum/volatility/institutional indicators.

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

// ─── VWMA (Volume Weighted MA) ────────────────────────────
pub struct VWMA(pub usize);
impl VWMA { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for VWMA {
    fn name(&self) -> &'static str { "VWMA" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.0-1 { results.push(IndicatorResult{name:"VWMA".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let (p_sum, v_sum): (f64, f64) = data[i+1-self.0..=i].iter().map(|c| (c.close*c.volume, c.volume)).fold((0.0,0.0),|(p,v),(a,b)|(p+a,v+b));
            let vwma = if v_sum > 0.0 { p_sum/v_sum } else { data[i].close };
            let dir = if data[i].close > vwma { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"VWMA".into(),value:vwma,signal:dir,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d >= self.0 }
}

// ─── TEMA (Triple EMA) ────────────────────────────────────
pub struct TEMA(pub usize);
impl TEMA { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for TEMA {
    fn name(&self) -> &'static str { "TEMA" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let e1 = ema_arr(&closes, self.0); let e2 = ema_arr(&e1, self.0); let e3 = ema_arr(&e2, self.0);
        let offset = closes.len()-e3.len(); let mut results = Vec::new();
        for i in 0..closes.len() {
            let idx = i.checked_sub(offset).unwrap_or(0).min(e3.len().saturating_sub(1));
            let val = if i >= offset+self.0*2 { 3.0*e1[i-offset] - 3.0*e2[idx] + e3[idx] } else { 0.0 };
            let dir = if val > 0.0 && closes[i] > val { SignalDirection::Bullish } else if val > 0.0 && closes[i] < val { SignalDirection::Bearish } else { SignalDirection::Neutral };
            results.push(IndicatorResult{name:"TEMA".into(),value:val,signal:dir,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0*4 }
}

// ─── SMMA (Smoothed MA / RMA) ─────────────────────────────
pub struct SMMA(pub usize);
impl SMMA { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for SMMA {
    fn name(&self) -> &'static str { "SMMA" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let mut results = Vec::new(); let mut smma = closes[..self.0].iter().sum::<f64>()/self.0 as f64;
        for i in 0..closes.len() {
            if i < self.0-1 { results.push(IndicatorResult{name:"SMMA".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            if i >= self.0 { smma = (smma*(self.0 as f64-1.0)+closes[i])/self.0 as f64; }
            let dir = if closes[i] > smma { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"SMMA".into(),value:smma,signal:dir,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d >= self.0 }
}

// ─── Anchored VWAP ───────────────────────────────────────
pub struct AnchoredVWAP;
impl AnchoredVWAP { pub fn new() -> Self { Self } }
impl Indicator for AnchoredVWAP {
    fn name(&self) -> &'static str { "AVWAP" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.is_empty() { return vec![]; }
        let mut results = Vec::new(); let mut cum_vp = 0.0; let mut cum_v = 0.0;
        for c in data {
            let tp = (c.high+c.low+c.close)/3.0; cum_vp += tp*c.volume; cum_v += c.volume;
            let avwap = if cum_v > 0.0 { cum_vp/cum_v } else { c.close };
            results.push(IndicatorResult{name:"AVWAP".into(),value:avwap,signal:if c.close>avwap{SignalDirection::Bullish}else{SignalDirection::Bearish},metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > 0 }
}

// ─── Vortex Indicator ─────────────────────────────────────
pub struct Vortex(pub usize);
impl Vortex { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for Vortex {
    fn name(&self) -> &'static str { "VORTEX" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.0 { results.push(IndicatorResult{name:"VORTEX".into(),value:1.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let (vp, vm): (f64, f64) = (i+1-self.0..=i).map(|j| {
                let tr = (data[j].high-data[j].low).max((data[j].high-data[j-1].close).abs()).max((data[j].low-data[j-1].close).abs());
                let v_plus = (data[j].high-data[j-1].low).abs(); let v_minus = (data[j].low-data[j-1].high).abs();
                (if tr>0.0{v_plus/tr}else{0.0}, if tr>0.0{v_minus/tr}else{0.0})
            }).fold((0.0,0.0),|(a,b),(x,y)|(a+x,b+y));
            let vi_plus = vp/self.0 as f64; let vi_minus = vm/self.0 as f64;
            let dir = if vi_plus > vi_minus { SignalDirection::Bullish } else { SignalDirection::Bearish };
            let mut meta = HashMap::new(); meta.insert("vi_plus".into(),vi_plus); meta.insert("vi_minus".into(),vi_minus);
            results.push(IndicatorResult{name:"VORTEX".into(),value:vi_plus-vi_minus,signal:dir,metadata:meta});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0+2 }
}

// ─── TSI (True Strength Index) ────────────────────────────
pub struct TSI { pub long: usize, pub short: usize }
impl TSI { pub fn new(l: usize, s: usize) -> Self { Self{ long: l, short: s } } }
impl Indicator for TSI {
    fn name(&self) -> &'static str { "TSI" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.len() < self.long+self.short+5 { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let mut pc: Vec<f64> = closes.windows(2).map(|w| w[1]-w[0]).collect();
        let abs_pc: Vec<f64> = pc.iter().map(|v| v.abs()).collect();
        let e1 = ema_arr(&pc, self.long); let e2 = ema_arr(&e1, self.short);
        let a1 = ema_arr(&abs_pc, self.long); let a2 = ema_arr(&a1, self.short);
        let offset = closes.len()-e2.len().min(a2.len());
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < offset+1 { results.push(IndicatorResult{name:"TSI".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let idx = i-offset-1; if idx >= e2.len().min(a2.len()) { results.push(IndicatorResult{name:"TSI".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let tsi = if a2[idx] != 0.0 { e2[idx]/a2[idx]*100.0 } else { 0.0 };
            let dir = if tsi > 0.0 { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"TSI".into(),value:tsi,signal:dir,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.long+self.short+5 }
}

// ─── RMI (Relative Momentum Index) ────────────────────────
pub struct RMI(pub usize);
impl RMI { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for RMI {
    fn name(&self) -> &'static str { "RMI" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let mut results = Vec::new(); results.push(IndicatorResult{name:"RMI".into(),value:50.0,signal:SignalDirection::Neutral,metadata:HashMap::new()});
        let mut gains = Vec::new(); let mut losses = Vec::new();
        for i in 4..closes.len() { let d = closes[i]-closes[i-4]; gains.push(d.max(0.0)); losses.push((-d).max(0.0)); }
        let mut ag = gains[..self.0.min(gains.len())].iter().sum::<f64>()/self.0 as f64;
        let mut al = losses[..self.0.min(losses.len())].iter().sum::<f64>()/self.0 as f64;
        for i in 0..gains.len() { if i > 0 { ag = (ag*(self.0 as f64-1.0)+gains[i])/self.0 as f64; al = (al*(self.0 as f64-1.0)+losses[i])/self.0 as f64; }
            let rmi = if al == 0.0 { 100.0 } else { 100.0-100.0/(1.0+ag/al) };
            let dir = if rmi > 70.0{SignalDirection::Overbought}else if rmi<30.0{SignalDirection::Oversold}else if rmi>50.0{SignalDirection::Bullish}else{SignalDirection::Bearish};
            results.push(IndicatorResult{name:"RMI".into(),value:rmi,signal:dir,metadata:HashMap::new()});
        }
        while results.len() < closes.len() { results.push(IndicatorResult{name:"RMI".into(),value:50.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); }
        results.truncate(closes.len());
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0+10 }
}

// ─── PPO (Percentage Price Oscillator) ────────────────────
pub struct PPO { pub fast: usize, pub slow: usize, pub signal: usize }
impl PPO { pub fn new(f: usize, s: usize, sig: usize) -> Self { Self{fast:f,slow:s,signal:sig} } }
impl Indicator for PPO {
    fn name(&self) -> &'static str { "PPO" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.len() < self.slow+self.signal+5 { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let ef = ema_arr(&closes, self.fast); let es = ema_arr(&closes, self.slow);
        let offset = closes.len()-es.len();
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < offset+self.signal { results.push(IndicatorResult{name:"PPO".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let ppo = if es[i-offset] != 0.0 { (ef[i-offset]-es[i-offset])/es[i-offset]*100.0 } else { 0.0 };
            let dir = if ppo > 0.0 { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"PPO".into(),value:ppo,signal:dir,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.slow+self.signal+5 }
}

// ─── APO (Absolute Price Oscillator) ──────────────────────
pub struct APO { pub fast: usize, pub slow: usize }
impl APO { pub fn new(f: usize, s: usize) -> Self { Self{fast:f,slow:s} } }
impl Indicator for APO {
    fn name(&self) -> &'static str { "APO" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.len() < self.slow+5 { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let ef = ema_arr(&closes, self.fast); let es = ema_arr(&closes, self.slow);
        let offset = closes.len()-es.len(); let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < offset { results.push(IndicatorResult{name:"APO".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let apo = ef[i-offset]-es[i-offset];
            let dir = if apo > 0.0 { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"APO".into(),value:apo,signal:dir,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.slow+5 }
}

// ─── Force Index ──────────────────────────────────────────
pub struct ForceIndex(pub usize);
impl ForceIndex { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for ForceIndex {
    fn name(&self) -> &'static str { "FORCE_IDX" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.len() < self.0+2 { return vec![]; }
        let mut results = Vec::new(); results.push(IndicatorResult{name:"FORCE_IDX".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()});
        for i in 0..data.len() {
            if i < 1 { results.push(IndicatorResult{name:"FORCE_IDX".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            if i < self.0 { results.push(IndicatorResult{name:"FORCE_IDX".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let fi: f64 = (i+1-self.0..=i).map(|j| (data[j].close-data[j-1].close)*data[j].volume).sum();
            let dir = if fi > 0.0 { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"FORCE_IDX".into(),value:fi/self.0 as f64,signal:dir,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0+2 }
}

// ─── Elder Ray (Bull/Bear Power) ─────────────────────────
pub struct ElderRay(pub usize);
impl ElderRay { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for ElderRay {
    fn name(&self) -> &'static str { "ELDER_RAY" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let closes: Vec<f64> = data.iter().map(|c|c.close).collect();
        let ema = ema_arr(&closes, self.0); let offset = closes.len()-ema.len();
        let mut results = Vec::new();
        for i in 0..closes.len() {
            if i < offset { results.push(IndicatorResult{name:"ELDER_RAY".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let idx = i-offset; let bull = data[i].high-ema[idx]; let bear = data[i].low-ema[idx];
            let mut meta = HashMap::new(); meta.insert("bull_power".into(),bull); meta.insert("bear_power".into(),bear);
            let dir = if bull > bear.abs() { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"ELDER_RAY".into(),value:bull+bear,signal:dir,metadata:meta});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0+5 }
}

// ─── Ease of Movement ─────────────────────────────────────
pub struct EaseOfMovement(pub usize);
impl EaseOfMovement { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for EaseOfMovement {
    fn name(&self) -> &'static str { "EOM" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.0 { results.push(IndicatorResult{name:"EOM".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let (dm, bv): (f64, f64) = (i+1-self.0..=i).map(|j| {
                if j==0 { return (0.0,0.0); }
                let mid = (data[j].high+data[j].low)/2.0 - (data[j-1].high+data[j-1].low)/2.0;
                let vol = if data[j].volume > 0.0 { data[j].volume/100_000.0 } else { 1.0 };
                (mid, data[j].high-data[j].low)
            }).fold((0.0,0.0),|(a,b),(x,y)|(a+x,b+y));
            let eom = if bv != 0.0 { dm/(bv/self.0 as f64) } else { 0.0 };
            let dir = if eom > 0.0 { SignalDirection::Bullish } else { SignalDirection::Bearish };
            results.push(IndicatorResult{name:"EOM".into(),value:eom,signal:dir,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d > self.0+2 }
}

// ─── Premium Discount ─────────────────────────────────────
pub struct PremiumDiscount(pub usize);
impl PremiumDiscount { pub fn new(p: usize) -> Self { Self(p) } }
impl Indicator for PremiumDiscount {
    fn name(&self) -> &'static str { "PD" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if !self.is_ready(data.len()) { return vec![]; }
        let mut results = Vec::new();
        for i in 0..data.len() {
            if i < self.0-1 { results.push(IndicatorResult{name:"PD".into(),value:50.0,signal:SignalDirection::Neutral,metadata:HashMap::new()}); continue; }
            let hh = data[i+1-self.0..=i].iter().map(|c|c.high).fold(f64::NEG_INFINITY,f64::max);
            let ll = data[i+1-self.0..=i].iter().map(|c|c.low).fold(f64::INFINITY,f64::min);
            let mid = (hh+ll)/2.0; let pos = if hh-ll>0.0{(data[i].close-ll)/(hh-ll)*100.0}else{50.0};
            let dir = if pos > 50.0 { SignalDirection::Bearish } else { SignalDirection::Bullish };
            let mut meta = HashMap::new(); meta.insert("position_pct".into(),pos); meta.insert("mid".into(),mid);
            results.push(IndicatorResult{name:"PD".into(),value:pos,signal:dir,metadata:meta});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d >= self.0 }
}

// ─── True Range (TR) ──────────────────────────────────────
pub struct TrueRange;
impl TrueRange { pub fn new() -> Self { Self } }
impl Indicator for TrueRange {
    fn name(&self) -> &'static str { "TRUE_RANGE" }
    fn compute(&self, data: &[OHLCV]) -> Vec<IndicatorResult> {
        if data.len() < 2 { return vec![]; }
        let mut results = Vec::new(); results.push(IndicatorResult{name:"TRUE_RANGE".into(),value:0.0,signal:SignalDirection::Neutral,metadata:HashMap::new()});
        for i in 1..data.len() {
            let tr = (data[i].high-data[i].low).max((data[i].high-data[i-1].close).abs()).max((data[i].low-data[i-1].close).abs());
            results.push(IndicatorResult{name:"TRUE_RANGE".into(),value:tr,signal:SignalDirection::Neutral,metadata:HashMap::new()});
        }
        results
    }
    fn is_ready(&self, d: usize) -> bool { d >= 2 }
}
