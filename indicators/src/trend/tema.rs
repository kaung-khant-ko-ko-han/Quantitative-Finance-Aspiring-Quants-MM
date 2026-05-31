use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};
use crate::trend::Ema;

pub struct Tema {
    pub period: usize,
}

impl Tema {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Tema {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "TEMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data for TEMA".into()));
        }
        // TEMA = 3*EMA1 - 3*EMA2 + EMA3
        // where EMA1 = EMA(data), EMA2 = EMA(EMA1), EMA3 = EMA(EMA2)
        let ema1 = Ema::new(self.period).calculate(input)?;
        let ema2 = Ema::new(self.period).calculate(&ema1)?;
        let ema3 = Ema::new(self.period).calculate(&ema2)?;

        let offset1 = ema1.len() - ema2.len();
        let offset2 = ema2.len() - ema3.len();

        let e1_trimmed: Vec<f64> = ema1.iter().skip(offset1 + offset2).copied().collect();
        let e2_trimmed: Vec<f64> = ema2.iter().skip(offset2).copied().collect();

        let result: Vec<f64> = e1_trimmed.iter()
            .zip(e2_trimmed.iter())
            .zip(ema3.iter())
            .map(|((&e1, &e2), &e3)| 3.0 * e1 - 3.0 * e2 + e3)
            .collect();
        Ok(result)
    }
}
