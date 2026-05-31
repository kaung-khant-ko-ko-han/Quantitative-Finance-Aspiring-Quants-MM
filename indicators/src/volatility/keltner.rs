use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};
use crate::trend::Ema;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct KeltnerOutput {
    pub middle: Vec<f64>,
    pub upper: Vec<f64>,
    pub lower: Vec<f64>,
}

pub struct KeltnerChannel {
    pub period: usize,
    pub multiplier: f64,
}

impl KeltnerChannel {
    pub fn new(period: usize, multiplier: f64) -> Self {
        Self { period, multiplier }
    }
}

impl Indicator for KeltnerChannel {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>);
    type Output = KeltnerOutput;

    fn name(&self) -> &'static str { "Keltner Channel" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.period + 1 {
            return Err(Error::Data("Insufficient data".into()));
        }

        let ema = Ema::new(self.period).calculate(close)?;
        let mut tr = vec![0.0; n];
        for i in 1..n {
            tr[i] = (high[i]-low[i]).max((high[i]-close[i-1]).abs()).max((low[i]-close[i-1]).abs());
        }
        let mut atr = vec![0.0; n];
        let sum_tr: f64 = tr[1..=self.period].iter().sum();
        atr[self.period] = sum_tr / self.period as f64;
        for i in self.period + 1..n {
            atr[i] = (atr[i-1] * (self.period as f64 - 1.0) + tr[i]) / self.period as f64;
        }

        let offset = n - ema.len();
        let mut upper = Vec::new();
        let mut lower = Vec::new();
        for (i, &m) in ema.iter().enumerate() {
            let idx = i + offset;
            upper.push(m + self.multiplier * atr[idx]);
            lower.push(m - self.multiplier * atr[idx]);
        }

        Ok(KeltnerOutput { middle: ema, upper, lower })
    }
}
