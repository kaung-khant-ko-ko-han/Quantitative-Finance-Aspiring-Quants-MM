use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct VwapOutput {
    pub vwap: Vec<f64>,
}

pub struct Vwap {
    pub anchored: bool,
}

impl Vwap {
    pub fn new() -> Self { Self { anchored: false } }
    pub fn anchored() -> Self { Self { anchored: true } }
}

impl Indicator for Vwap {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close, volume
    type Output = VwapOutput;

    fn name(&self) -> &'static str { "VWAP" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close, volume) = input;
        let n = high.len().min(low.len()).min(close.len()).min(volume.len());
        if n == 0 { return Err(Error::Data("Empty data".into())); }

        let tp: Vec<f64> = (0..n).map(|i| (high[i] + low[i] + close[i]) / 3.0).collect();
        let mut vwap = Vec::with_capacity(n);
        let mut cum_pv = 0.0;
        let mut cum_vol = 0.0;

        for i in 0..n {
            cum_pv += tp[i] * volume[i];
            cum_vol += volume[i];
            vwap.push(if cum_vol != 0.0 { cum_pv / cum_vol } else { tp[i] });
        }
        Ok(VwapOutput { vwap })
    }
}

/// Anchored VWAP — starts computation from a specific index
pub struct AnchoredVwap {
    pub anchor_idx: Option<usize>,
}

impl AnchoredVwap {
    pub fn new() -> Self { Self { anchor_idx: None } }
    pub fn from_index(idx: usize) -> Self { Self { anchor_idx: Some(idx) } }
}

impl Indicator for AnchoredVwap {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>);
    type Output = VwapOutput;

    fn name(&self) -> &'static str { "Anchored VWAP" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close, volume) = input;
        let n = high.len().min(low.len()).min(close.len()).min(volume.len());
        if n == 0 { return Err(Error::Data("Empty data".into())); }

        let anchor = self.anchor_idx.unwrap_or(0).min(n - 1);
        let tp: Vec<f64> = (0..n).map(|i| (high[i] + low[i] + close[i]) / 3.0).collect();

        let mut result = vec![f64::NAN; anchor]; // Before anchor: NAN
        let mut cum_pv = 0.0;
        let mut cum_vol = 0.0;

        for i in anchor..n {
            cum_pv += tp[i] * volume[i];
            cum_vol += volume[i];
            result.push(if cum_vol != 0.0 { cum_pv / cum_vol } else { tp[i] });
        }

        Ok(VwapOutput { vwap: result })
    }
}
