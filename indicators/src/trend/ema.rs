use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Ema {
    pub period: usize,
    pub smoothing: f64,
}

impl Ema {
    pub fn new(period: usize) -> Self {
        Self { period, smoothing: 2.0 / (period + 1) as f64 }
    }

    pub fn with_smoothing(period: usize, smoothing: f64) -> Self {
        Self { period, smoothing }
    }

    pub fn calculate_slice(data: &[f64], period: usize) -> Result<Vec<f64>> {
        let ema = Self::new(period);
        ema.calculate(&data.to_vec())
    }
}

impl Indicator for Ema {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "EMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data(format!(
                "Input length {} < period {}", input.len(), self.period
            )));
        }
        let mut result = Vec::with_capacity(input.len() - self.period + 1);
        // First EMA = SMA of first period
        let init_sum: f64 = input[..self.period].iter().sum();
        let mut prev_ema = init_sum / self.period as f64;
        result.push(prev_ema);
        // Subsequent EMAs
        for &price in input[self.period..].iter() {
            let ema = (price - prev_ema) * self.smoothing + prev_ema;
            result.push(ema);
            prev_ema = ema;
        }
        Ok(result)
    }
}
