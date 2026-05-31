use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct RSquaredTrendStrength {
    pub period: usize,
}

impl RSquaredTrendStrength {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for RSquaredTrendStrength {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "R-Squared Trend Strength"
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
            let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_x2 - sum_x * sum_x);
            let intercept = (sum_y - slope * sum_x) / n;
            let y_mean = sum_y / n;
            let ss_res: f64 = window.iter().enumerate()
                .map(|(j, &y)| (y - (slope * j as f64 + intercept)).powi(2)).sum();
            let ss_tot: f64 = window.iter().map(|&y| (y - y_mean).powi(2)).sum();
            let r2 = if ss_tot != 0.0 { 1.0 - ss_res / ss_tot } else { 0.0 };
            result.push(r2);
        }
        Ok(result)
    }
}
