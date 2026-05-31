use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct TrendIntensityIndex {
    pub period: usize,
}

impl TrendIntensityIndex {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for TrendIntensityIndex {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "Trend Intensity Index"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }
        // TII = sum of consecutive gains/losses / total movement
        let mut result = Vec::with_capacity(input.len() - self.period + 1);
        for i in self.period..input.len() {
            let start = i - self.period + 1;
            let mut net = 0.0;
            for j in start..=i {
                let diff = input[j] - input[j - 1];
                net += diff;
            }
            let total_move: f64 = (start..=i).map(|j| (input[j] - input[j - 1]).abs()).sum();
            let tii = if total_move != 0.0 { net / total_move } else { 0.0 };
            result.push(tii * 100.0); // 0-100 scale
        }
        Ok(result)
    }
}
