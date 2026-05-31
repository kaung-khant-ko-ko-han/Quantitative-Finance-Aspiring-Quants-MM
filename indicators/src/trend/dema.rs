use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};
use crate::trend::Ema;

pub struct Dema {
    pub period: usize,
}

impl Dema {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Dema {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "DEMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data for DEMA".into()));
        }
        // DEMA = 2 * EMA - EMA(EMA)
        let ema1 = Ema::new(self.period).calculate(input)?;
        let ema2 = Ema::new(self.period).calculate(&ema1)?;

        let offset = ema1.len() - ema2.len();
        let result: Vec<f64> = ema1.iter()
            .skip(offset)
            .zip(ema2.iter())
            .map(|(e1, e2)| 2.0 * e1 - e2)
            .collect();
        Ok(result)
    }
}
