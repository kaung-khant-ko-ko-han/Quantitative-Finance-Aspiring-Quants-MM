use qrsdk_core::traits::Indicator;
use qrsdk_core::error::Result;
use crate::trend::Sma;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BollingerOutput {
    pub middle: Vec<f64>,
    pub upper: Vec<f64>,
    pub lower: Vec<f64>,
    pub bandwidth: Vec<f64>,
}

pub struct BollingerBands {
    pub period: usize,
    pub std_dev: f64,
}

impl BollingerBands {
    pub fn new(period: usize, std_dev: f64) -> Self {
        Self { period, std_dev }
    }
}

impl Indicator for BollingerBands {
    type Input = Vec<f64>;
    type Output = BollingerOutput;

    fn name(&self) -> &'static str {
        "Bollinger Bands"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let middle = Sma::new(self.period).calculate(input)?;

        let mut upper = Vec::with_capacity(middle.len());
        let mut lower = Vec::with_capacity(middle.len());
        let mut bandwidth = Vec::with_capacity(middle.len());

        // middle[0] corresponds to input[self.period-1]
        for (i, &m) in middle.iter().enumerate() {
            let data_idx = i + self.period;
            let window = &input[data_idx - self.period..data_idx];
            let variance: f64 = window.iter().map(|&v| (v - m).powi(2)).sum::<f64>() / self.period as f64;
            let std = variance.sqrt();

            upper.push(m + self.std_dev * std);
            lower.push(m - self.std_dev * std);
            let bw = if m != 0.0 { (upper[i] - lower[i]) / m * 100.0 } else { 0.0 };
            bandwidth.push(bw);
        }

        Ok(BollingerOutput { middle, upper, lower, bandwidth })
    }
}
