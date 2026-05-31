use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};
use crate::trend::Ema;

pub struct Trix {
    pub period: usize,
}

impl Trix {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Trix {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "TRIX"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period * 3 {
            return Err(Error::Data("Insufficient data for TRIX".into()));
        }
        // Triple EMA
        let ema1 = Ema::new(self.period).calculate(input)?;
        let ema2 = Ema::new(self.period).calculate(&ema1)?;
        let ema3 = Ema::new(self.period).calculate(&ema2)?;

        // Rate of change of triple EMA
        let mut result = Vec::with_capacity(ema3.len() - 1);
        for i in 1..ema3.len() {
            let roc = if ema3[i - 1] != 0.0 {
                (ema3[i] - ema3[i - 1]) / ema3[i - 1] * 100.0
            } else {
                0.0
            };
            result.push(roc);
        }
        Ok(result)
    }
}
