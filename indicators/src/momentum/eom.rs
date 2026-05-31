use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct EaseOfMovement {
    pub period: usize,
}

impl EaseOfMovement {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for EaseOfMovement {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, volume
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "Ease of Movement"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, volume) = input;
        let n = high.len().min(low.len()).min(volume.len());
        if n < 2 {
            return Err(Error::Data("Insufficient data".into()));
        }

        let mut eom = Vec::with_capacity(n - 1);
        for i in 1..n {
            let mid_move = ((high[i] + low[i]) / 2.0) - ((high[i - 1] + low[i - 1]) / 2.0);
            let vol_factor = if volume[i] != 0.0 {
                (high[i] - low[i]) / volume[i]
            } else {
                0.0
            };
            eom.push(if vol_factor != 0.0 { mid_move / vol_factor } else { 0.0 });
        }

        // SMA if period > 1
        if self.period <= 1 {
            return Ok(eom);
        }
        let mut result = Vec::new();
        for i in self.period - 1..eom.len() {
            let sum: f64 = eom[(i + 1 - self.period)..=i].iter().sum();
            result.push(sum / self.period as f64);
        }
        Ok(result)
    }
}
