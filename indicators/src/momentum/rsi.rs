use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Rsi {
    pub period: usize,
}

impl Rsi {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Rsi {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "RSI"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period + 1 {
            return Err(Error::Data(format!(
                "Input length {} < period+1 {}", input.len(), self.period + 1
            )));
        }
        let mut gains = Vec::new();
        let mut losses = Vec::new();
        for i in 1..input.len() {
            let diff = input[i] - input[i - 1];
            gains.push(diff.max(0.0));
            losses.push((-diff).max(0.0));
        }

        let mut rsi_values = Vec::with_capacity(input.len());
        // Initial SMA of gains/losses
        let avg_gain: f64 = gains[..self.period].iter().sum::<f64>() / self.period as f64;
        let avg_loss: f64 = losses[..self.period].iter().sum::<f64>() / self.period as f64;

        for _ in 0..self.period {
            rsi_values.push(50.0); // padding
        }

        let mut prev_avg_gain = avg_gain;
        let mut prev_avg_loss = avg_loss;

        for i in self.period..gains.len() {
            let avg_gain = (prev_avg_gain * (self.period as f64 - 1.0) + gains[i]) / self.period as f64;
            let avg_loss = (prev_avg_loss * (self.period as f64 - 1.0) + losses[i]) / self.period as f64;

            let rs = if avg_loss == 0.0 { 100.0 } else { avg_gain / avg_loss };
            let rsi = 100.0 - (100.0 / (1.0 + rs));
            rsi_values.push(rsi);

            prev_avg_gain = avg_gain;
            prev_avg_loss = avg_loss;
        }

        Ok(rsi_values)
    }
}
