use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Roc {
    pub period: usize,
}

impl Roc {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Roc {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "ROC"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period + 1 {
            return Err(Error::Data("Insufficient data".into()));
        }
        let mut result = Vec::with_capacity(input.len() - self.period);
        for i in self.period..input.len() {
            let roc = if input[i - self.period] != 0.0 {
                (input[i] - input[i - self.period]) / input[i - self.period] * 100.0
            } else {
                0.0
            };
            result.push(roc);
        }
        Ok(result)
    }
}
