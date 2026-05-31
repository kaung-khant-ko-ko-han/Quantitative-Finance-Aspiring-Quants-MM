use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Tsi {
    pub fast_period: usize,
    pub slow_period: usize,
}

impl Tsi {
    pub fn new() -> Self {
        Self { fast_period: 13, slow_period: 25 }
    }
}

impl Indicator for Tsi {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "TSI"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < 2 {
            return Err(Error::Data("Insufficient data".into()));
        }
        // Momentum = price - previous price
        let mut momentum = Vec::with_capacity(input.len() - 1);
        for i in 1..input.len() {
            momentum.push(input[i] - input[i - 1]);
        }

        // Double EMA the momentum and absolute momentum
        let mut ema1 = vec![0.0; momentum.len()];
        let mut ema1_abs = vec![0.0; momentum.len()];
        let slow_alpha = 2.0 / (self.slow_period + 1) as f64;

        ema1[0] = momentum[0];
        ema1_abs[0] = momentum[0].abs();
        for i in 1..momentum.len() {
            ema1[i] = ema1[i - 1] + slow_alpha * (momentum[i] - ema1[i - 1]);
            ema1_abs[i] = ema1_abs[i - 1] + slow_alpha * (momentum[i].abs() - ema1_abs[i - 1]);
        }

        // Second EMA
        let fast_alpha = 2.0 / (self.fast_period + 1) as f64;
        let mut ema2 = vec![0.0; ema1.len()];
        let mut ema2_abs = vec![0.0; ema1.len()];
        ema2[0] = ema1[0];
        ema2_abs[0] = ema1_abs[0];
        for i in 1..ema1.len() {
            ema2[i] = ema2[i - 1] + fast_alpha * (ema1[i] - ema2[i - 1]);
            ema2_abs[i] = ema2_abs[i - 1] + fast_alpha * (ema1_abs[i] - ema2_abs[i - 1]);
        }

        let result: Vec<f64> = ema2.iter().zip(ema2_abs.iter())
            .map(|(num, den)| if *den != 0.0 { *num / *den * 100.0 } else { 0.0 })
            .collect();

        // Trim to produce same-length output
        Ok(result[self.slow_period..].to_vec())
    }
}
