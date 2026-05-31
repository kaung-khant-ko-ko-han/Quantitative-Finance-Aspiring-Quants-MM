use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Rmi {
    pub period: usize,
    pub momentum_period: usize,
}

impl Rmi {
    pub fn new(period: usize) -> Self {
        Self { period, momentum_period: period }
    }
}

impl Indicator for Rmi {
    type Input = Vec<f64>;
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "RMI"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.period + self.momentum_period {
            return Err(Error::Data("Insufficient data".into()));
        }
        // RMI = RSI on price changes over M periods
        let mut changes = Vec::with_capacity(input.len() - self.momentum_period);
        for i in self.momentum_period..input.len() {
            changes.push(input[i] - input[i - self.momentum_period]);
        }

        // Apply RSI formula
        let mut rmi = Vec::with_capacity(changes.len());
        let mut gains = Vec::with_capacity(changes.len());
        let mut losses = Vec::with_capacity(changes.len());

        for &c in &changes {
            gains.push(c.max(0.0));
            losses.push((-c).max(0.0));
        }

        let avg_gain: f64 = gains[..self.period].iter().sum::<f64>() / self.period as f64;
        let avg_loss: f64 = losses[..self.period].iter().sum::<f64>() / self.period as f64;

        for _ in 0..self.period {
            rmi.push(50.0);
        }

        let mut prev_gain = avg_gain;
        let mut prev_loss = avg_loss;

        for i in self.period..gains.len() {
            prev_gain = (prev_gain * (self.period as f64 - 1.0) + gains[i]) / self.period as f64;
            prev_loss = (prev_loss * (self.period as f64 - 1.0) + losses[i]) / self.period as f64;
            let rs = if prev_loss != 0.0 { prev_gain / prev_loss } else { 100.0 };
            rmi.push(100.0 - 100.0 / (1.0 + rs));
        }

        Ok(rmi)
    }
}
