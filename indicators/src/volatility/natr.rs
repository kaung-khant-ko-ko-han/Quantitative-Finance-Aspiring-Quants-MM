use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Natr {
    pub period: usize,
}

impl Natr {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Natr {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "NATR"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.period + 1 {
            return Err(Error::Data("Insufficient data".into()));
        }
        let mut tr = vec![0.0; n];
        for i in 1..n {
            tr[i] = (high[i]-low[i]).max((high[i]-close[i-1]).abs()).max((low[i]-close[i-1]).abs());
        }
        let mut natr = Vec::new();
        let sum_tr: f64 = tr[1..=self.period].iter().sum();
        let mut atr = sum_tr / self.period as f64;
        natr.push(if close[self.period] != 0.0 { atr / close[self.period] * 100.0 } else { 0.0 });
        for i in self.period + 1..n {
            atr = (atr * (self.period as f64 - 1.0) + tr[i]) / self.period as f64;
            natr.push(if close[i] != 0.0 { atr / close[i] * 100.0 } else { 0.0 });
        }
        Ok(natr)
    }
}
