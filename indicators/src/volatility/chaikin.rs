use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct ChaikinVolatility {
    pub period: usize,
    pub roc_period: usize,
}

impl ChaikinVolatility {
    pub fn new(period: usize) -> Self {
        Self { period, roc_period: 10 }
    }
}

impl Indicator for ChaikinVolatility {
    type Input = (Vec<f64>, Vec<f64>);
    type Output = Vec<f64>;

    fn name(&self) -> &'static str { "Chaikin Volatility" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low) = input;
        let n = high.len().min(low.len());
        if n < self.period + self.roc_period {
            return Err(Error::Data("Insufficient data".into()));
        }
        // HL spread
        let mut hl = Vec::with_capacity(n);
        for i in 0..n {
            hl.push(high[i] - low[i]);
        }
        // EMA of HL
        let alpha = 2.0 / (self.period + 1) as f64;
        let mut ema = Vec::with_capacity(hl.len());
        ema.push(hl[0]);
        for i in 1..hl.len() {
            ema.push(ema[i-1] + alpha * (hl[i] - ema[i-1]));
        }
        // Rate of change
        let mut result = Vec::new();
        for i in self.roc_period..ema.len() {
            let roc = if ema[i - self.roc_period] != 0.0 {
                (ema[i] - ema[i - self.roc_period]) / ema[i - self.roc_period] * 100.0
            } else { 0.0 };
            result.push(roc);
        }
        Ok(result)
    }
}
