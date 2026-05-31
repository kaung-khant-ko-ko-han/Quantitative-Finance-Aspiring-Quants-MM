use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct VolatilityRatio {
    pub period: usize,
}

impl VolatilityRatio {
    pub fn new(period: usize) -> Self { Self { period } }
}

impl Indicator for VolatilityRatio {
    type Input = (Vec<f64>, Vec<f64>); // high, low
    type Output = Vec<f64>;

    fn name(&self) -> &'static str { "Volatility Ratio" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low) = input;
        let n = high.len().min(low.len());
        if n < self.period + 1 {
            return Err(Error::Data("Insufficient data".into()));
        }
        let mut result = Vec::with_capacity(n - self.period);
        for i in self.period..n {
            let window_start = i - self.period;
            let today_range = high[i] - low[i];
            let max_range = (window_start..i).map(|j| high[j] - low[j]).fold(f64::NEG_INFINITY, f64::max);
            result.push(if max_range != 0.0 { today_range / max_range } else { 0.0 });
        }
        Ok(result)
    }
}
