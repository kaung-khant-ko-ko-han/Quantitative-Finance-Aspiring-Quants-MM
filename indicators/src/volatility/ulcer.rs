use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct UlcerIndex {
    pub period: usize,
}

impl UlcerIndex {
    pub fn new(period: usize) -> Self { Self { period } }
}

impl Indicator for UlcerIndex {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str { "Ulcer Index" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }
        let mut result = Vec::with_capacity(input.len() - self.period + 1);
        for i in self.period - 1..input.len() {
            let start = i + 1 - self.period;
            let max_close = input[start..=i].iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let mut sum_sq = 0.0;
            for &c in &input[start..=i] {
                let pct_drawdown = (c - max_close) / max_close * 100.0;
                sum_sq += pct_drawdown * pct_drawdown;
            }
            result.push((sum_sq / self.period as f64).sqrt());
        }
        Ok(result)
    }
}
