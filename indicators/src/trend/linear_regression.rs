use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct LinearRegression {
    pub period: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LinRegOutput {
    pub trendline: Vec<f64>,
    pub slope: Vec<f64>,
    pub r_squared: Vec<f64>,
}

impl LinearRegression {
    pub fn new(period: usize) -> Self {
        Self { period }
    }

    /// Calculate linear regression on a slice: returns (slope, intercept, r_squared)
    pub fn regress(data: &[f64]) -> (f64, f64, f64) {
        let n = data.len() as f64;
        let sum_x = (0..data.len()).sum::<usize>() as f64;
        let sum_y: f64 = data.iter().sum();
        let sum_xy: f64 = data.iter().enumerate().map(|(i, &y)| i as f64 * y).sum();
        let sum_x2: f64 = (0..data.len()).map(|i| (i as f64).powi(2)).sum();

        let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_x2 - sum_x * sum_x);
        let intercept = (sum_y - slope * sum_x) / n;

        // R-squared
        let y_mean = sum_y / n;
        let ss_res: f64 = data.iter().enumerate()
            .map(|(i, &y)| (y - (slope * i as f64 + intercept)).powi(2)).sum();
        let ss_tot: f64 = data.iter().map(|&y| (y - y_mean).powi(2)).sum();
        let r_squared = if ss_tot != 0.0 { 1.0 - ss_res / ss_tot } else { 0.0 };

        (slope, intercept, r_squared)
    }
}

impl Indicator for LinearRegression {
    type Input = Vec<f64>;
    type Output = LinRegOutput;

    fn name(&self) -> &'static str {
        "Linear Regression"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }

        let mut trendline = Vec::with_capacity(input.len() - self.period + 1);
        let mut slope = Vec::with_capacity(input.len() - self.period + 1);
        let mut r_squared = Vec::with_capacity(input.len() - self.period + 1);

        for i in self.period - 1..input.len() {
            let start = i + 1 - self.period;
            let window = &input[start..=i];
            let (s, intercept, r2) = Self::regress(window);
            slope.push(s);
            r_squared.push(r2);
            // Trendline value at the last point
            trendline.push(s * (self.period - 1) as f64 + intercept);
        }

        Ok(LinRegOutput { trendline, slope, r_squared })
    }
}
