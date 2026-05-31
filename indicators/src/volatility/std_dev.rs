use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct StdDev {
    pub period: usize,
}

impl StdDev {
    pub fn new(period: usize) -> Self { Self { period } }
}

impl Indicator for StdDev {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str { "Standard Deviation" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }
        let mut result = Vec::with_capacity(input.len() - self.period + 1);
        for i in self.period - 1..input.len() {
            let start = i + 1 - self.period;
            let window = &input[start..=i];
            let mean: f64 = window.iter().sum::<f64>() / self.period as f64;
            let variance: f64 = window.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / self.period as f64;
            result.push(variance.sqrt());
        }
        Ok(result)
    }
}
