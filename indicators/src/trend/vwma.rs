use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Vwma {
    pub period: usize,
}

impl Vwma {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Vwma {
    type Input = (Vec<f64>, Vec<f64>); // (close, volume)
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "VWMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (close, volume) = input;
        if close.len() < self.period || volume.len() < self.period {
            return Err(Error::Data("Insufficient data for VWMA".into()));
        }
        let n = close.len().min(volume.len());
        let mut result = Vec::with_capacity(n - self.period + 1);

        for i in self.period - 1..n {
            let start = i + 1 - self.period;
            let mut pv_sum = 0.0;
            let mut vol_sum = 0.0;
            for j in start..=i {
                pv_sum += close[j] * volume[j];
                vol_sum += volume[j];
            }
            result.push(if vol_sum != 0.0 { pv_sum / vol_sum } else { 0.0 });
        }
        Ok(result)
    }
}
