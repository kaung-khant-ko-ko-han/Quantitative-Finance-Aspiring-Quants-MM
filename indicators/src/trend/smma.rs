use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Smma {
    pub period: usize,
}

impl Smma {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Smma {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "SMMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }
        let mut result = Vec::with_capacity(input.len() - self.period + 1);

        let sum: f64 = input[..self.period].iter().sum();
        let mut smma = sum / self.period as f64;
        result.push(smma);

        for &price in input[self.period..].iter() {
            smma = (smma * (self.period as f64 - 1.0) + price) / self.period as f64;
            result.push(smma);
        }
        Ok(result)
    }
}
