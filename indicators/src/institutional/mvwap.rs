use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Mvwap {
    pub period: usize,
}

impl Mvwap {
    pub fn new(period: usize) -> Self { Self { period } }
}

impl Indicator for Mvwap {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close, volume
    type Output = Vec<f64>;

    fn name(&self) -> &'static str { "MVWAP" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close, volume) = input;
        let n = high.len().min(low.len()).min(close.len()).min(volume.len());
        if n < self.period { return Err(Error::Data("Insufficient data".into())); }

        let tp: Vec<f64> = (0..n).map(|i| (high[i] + low[i] + close[i]) / 3.0).collect();
        let mut result = Vec::with_capacity(n - self.period + 1);
        for i in self.period - 1..n {
            let start = i + 1 - self.period;
            let pv_sum: f64 = (start..=i).map(|j| tp[j] * volume[j]).sum();
            let vol_sum: f64 = volume[start..=i].iter().sum();
            result.push(if vol_sum != 0.0 { pv_sum / vol_sum } else { tp[i] });
        }
        Ok(result)
    }
}
