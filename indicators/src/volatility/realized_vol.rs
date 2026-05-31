use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct RealizedVolatility {
    pub period: usize,
}

impl RealizedVolatility {
    pub fn new(period: usize) -> Self { Self { period } }
}

impl Indicator for RealizedVolatility {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str { "Realized Volatility" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period + 1 {
            return Err(Error::Data("Insufficient data".into()));
        }
        let mut log_returns = Vec::with_capacity(input.len() - 1);
        for i in 1..input.len() {
            log_returns.push((input[i] / input[i - 1]).ln());
        }
        let mut rv = Vec::new();
        for i in self.period - 1..log_returns.len() {
            let start = i + 1 - self.period;
            let sum_sq: f64 = log_returns[start..=i].iter().map(|&r| r * r).sum();
            rv.push((sum_sq / self.period as f64).sqrt() * 100.0);
        }
        Ok(rv)
    }
}
