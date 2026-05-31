use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Kama {
    pub period: usize,
    pub fast_period: usize,
    pub slow_period: usize,
}

impl Kama {
    pub fn new(period: usize) -> Self {
        Self { period, fast_period: 2, slow_period: 30 }
    }

    pub fn with_parameters(period: usize, fast: usize, slow: usize) -> Self {
        Self { period, fast_period: fast, slow_period: slow }
    }
}

impl Indicator for Kama {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "KAMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data for KAMA".into()));
        }

        let fast_sc = 2.0 / (self.fast_period + 1) as f64;
        let slow_sc = 2.0 / (self.slow_period + 1) as f64;

        let mut kama = vec![0.0; input.len()];
        // First value = SMA
        let sum: f64 = input[..self.period].iter().sum();
        kama[self.period - 1] = sum / self.period as f64;

        for i in self.period..input.len() {
            let change = (input[i] - input[i - self.period]).abs();
            let mut volatility = 0.0;
            for j in (i - self.period + 1)..=i {
                volatility += (input[j] - input[j - 1]).abs();
            }

            let er = if volatility != 0.0 { change / volatility } else { 0.0 };
            let sc = (er * (fast_sc - slow_sc) + slow_sc).powi(2);
            kama[i] = kama[i - 1] + sc * (input[i] - kama[i - 1]);
        }

        Ok(kama[kama.len() - (input.len() - self.period + 1)..].to_vec())
    }
}
