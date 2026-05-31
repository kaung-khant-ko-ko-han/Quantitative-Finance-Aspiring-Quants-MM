use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};
use crate::trend::Wma;

pub struct Hma {
    pub period: usize,
}

impl Hma {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Hma {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "HMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data for HMA".into()));
        }
        // HMA = WMA(2 * WMA(n/2) - WMA(n), sqrt(n))
        let half_period = (self.period as f64 / 2.0).ceil() as usize;
        let sqrt_period = (self.period as f64).sqrt() as usize;

        let wma_half = Wma::new(half_period).calculate(input)?;
        let wma_full = Wma::new(self.period).calculate(input)?;

        // Align: both start from their respective periods
        let offset = self.period - half_period;
        let raw_hma: Vec<f64> = wma_half.iter()
            .skip(offset)
            .zip(wma_full.iter())
            .map(|(a, b)| 2.0 * a - b)
            .collect();

        Wma::new(sqrt_period).calculate(&raw_hma)
    }
}
