use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct CorrelationCoefficient {
    pub period: usize,
}

impl CorrelationCoefficient {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for CorrelationCoefficient {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "Correlation Coefficient"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }
        let mut result = Vec::with_capacity(input.len() - self.period + 1);
        for i in self.period - 1..input.len() {
            let start = i + 1 - self.period;
            let window = &input[start..=i];
            let n = window.len() as f64;
            let sum_x = (0..window.len()).sum::<usize>() as f64;
            let sum_y: f64 = window.iter().sum();
            let sum_xy: f64 = window.iter().enumerate().map(|(j, &y)| j as f64 * y).sum();
            let sum_x2: f64 = (0..window.len()).map(|j| (j as f64).powi(2)).sum();
            let sum_y2: f64 = window.iter().map(|&y| y * y).sum();

            let numerator = n * sum_xy - sum_x * sum_y;
            let denom = ((n * sum_x2 - sum_x * sum_x) * (n * sum_y2 - sum_y * sum_y)).sqrt();
            let r = if denom != 0.0 { numerator / denom } else { 0.0 };
            result.push(r.clamp(-1.0, 1.0));
        }
        Ok(result)
    }
}
