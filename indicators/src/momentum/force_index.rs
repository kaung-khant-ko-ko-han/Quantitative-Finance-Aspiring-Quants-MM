use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct ForceIndex {
    pub period: usize,
}

impl ForceIndex {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for ForceIndex {
    type Input = (Vec<f64>, Vec<f64>); // close, volume
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "Force Index"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (close, volume) = input;
        let n = close.len().min(volume.len());
        if n < 2 {
            return Err(Error::Data("Insufficient data".into()));
        }

        let mut force = Vec::with_capacity(n - 1);
        for i in 1..n {
            force.push((close[i] - close[i - 1]) * volume[i]);
        }

        if self.period <= 1 {
            return Ok(force);
        }

        // EMA of force
        let alpha = 2.0 / (self.period + 1) as f64;
        let mut ema = Vec::with_capacity(force.len());
        ema.push(force[0]);
        for i in 1..force.len() {
            ema.push(ema[i - 1] + alpha * (force[i] - ema[i - 1]));
        }
        Ok(ema)
    }
}
