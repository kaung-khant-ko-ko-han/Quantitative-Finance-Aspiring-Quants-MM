use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct WilliamsR {
    pub period: usize,
}

impl WilliamsR {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for WilliamsR {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "Williams %R"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }

        let mut result = Vec::with_capacity(n - self.period + 1);
        for i in self.period - 1..n {
            let start = i + 1 - self.period;
            let hh = high[start..=i].iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let ll = low[start..=i].iter().cloned().fold(f64::INFINITY, f64::min);
            let wr = if hh != ll { (hh - close[i]) / (hh - ll) * -100.0 } else { -50.0 };
            result.push(wr);
        }
        Ok(result)
    }
}
