use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Zlema {
    pub period: usize,
}

impl Zlema {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Zlema {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "ZLEMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }
        let lag = (self.period - 1) / 2;
        let smoothing = 2.0 / (self.period + 1) as f64;

        let mut zlema = Vec::with_capacity(input.len() - lag);

        // First value = price[lag]
        zlema.push(input[lag]);

        for i in (lag + 1)..input.len() {
            let zlema_price = 2.0 * input[i] - input[i - lag];
            let val = zlema.last().unwrap() + smoothing * (zlema_price - zlema.last().unwrap());
            zlema.push(val);
        }

        // Trim to standard output length
        let trim = zlema.len() - (input.len() - self.period + 1);
        Ok(zlema[trim..].to_vec())
    }
}
