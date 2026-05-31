use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct HistoricalVolatility {
    pub period: usize,
}

impl HistoricalVolatility {
    pub fn new(period: usize) -> Self { Self { period } }
}

impl Indicator for HistoricalVolatility {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str { "Historical Volatility" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period + 1 {
            return Err(Error::Data("Insufficient data".into()));
        }
        // Log returns
        let mut log_returns = Vec::with_capacity(input.len() - 1);
        for i in 1..input.len() {
            log_returns.push((input[i] / input[i - 1]).ln());
        }

        let mut hv = Vec::with_capacity(log_returns.len() - self.period + 1);
        for i in self.period - 1..log_returns.len() {
            let start = i + 1 - self.period;
            let window = &log_returns[start..=i];
            let mean: f64 = window.iter().sum::<f64>() / self.period as f64;
            let variance: f64 = window.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / (self.period - 1) as f64;
            // Annualized: multiply by sqrt(252) for daily data
            hv.push(variance.sqrt() * 100.0); // percentage
        }
        Ok(hv)
    }
}
