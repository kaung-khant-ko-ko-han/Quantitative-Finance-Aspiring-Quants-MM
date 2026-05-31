use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Wma {
    pub period: usize,
}

impl Wma {
    pub fn new(period: usize) -> Self {
        Self { period }
    }

    pub fn calculate_slice(data: &[f64], period: usize) -> Result<Vec<f64>> {
        let wma = Self::new(period);
        wma.calculate(&data.to_vec())
    }
}

impl Indicator for Wma {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "WMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data(format!(
                "Input length {} < period {}", input.len(), self.period
            )));
        }
        let weight_sum = self.period * (self.period + 1) / 2;
        let mut result = Vec::with_capacity(input.len() - self.period + 1);

        for window in input.windows(self.period) {
            let wsum: f64 = window.iter().enumerate()
                .map(|(i, &v)| v * (i + 1) as f64)
                .sum();
            result.push(wsum / weight_sum as f64);
        }
        Ok(result)
    }
}
