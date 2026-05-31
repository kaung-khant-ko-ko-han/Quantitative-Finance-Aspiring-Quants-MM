use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Cci {
    pub period: usize,
}

impl Cci {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Cci {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "CCI"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }

        let tp: Vec<f64> = (0..n).map(|i| (high[i] + low[i] + close[i]) / 3.0).collect();

        let mut result = Vec::with_capacity(n - self.period + 1);
        for i in self.period - 1..n {
            let start = i + 1 - self.period;
            let mean_tp: f64 = tp[start..=i].iter().sum::<f64>() / self.period as f64;
            let mad: f64 = tp[start..=i].iter().map(|&x| (x - mean_tp).abs()).sum::<f64>() / self.period as f64;
            let cci = if mad != 0.0 { (tp[i] - mean_tp) / (0.015 * mad) } else { 0.0 };
            result.push(cci);
        }
        Ok(result)
    }
}
