use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Sma {
    pub period: usize,
    values: Vec<f64>,
}

impl Sma {
    pub fn new(period: usize) -> Self {
        Self { period, values: Vec::new() }
    }

    pub fn calculate_slice(data: &[f64], period: usize) -> Result<Vec<f64>> {
        if data.len() < period {
            return Err(Error::Data(format!(
                "Input length {} < period {}", data.len(), period
            )));
        }
        let mut result = Vec::with_capacity(data.len() - period + 1);
        for window in data.windows(period) {
            let sum: f64 = window.iter().sum();
            result.push(sum / period as f64);
        }
        Ok(result)
    }
}

impl Indicator for Sma {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "SMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        Self::calculate_slice(input, self.period)
    }
}
