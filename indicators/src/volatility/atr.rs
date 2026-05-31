use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Atr {
    pub period: usize,
}

impl Atr {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Atr {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "ATR"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        if high.len() < 2 || low.len() < 2 || close.len() < 2 {
            return Err(Error::Data("Insufficient data for ATR".into()));
        }

        let mut tr_values = Vec::with_capacity(high.len() - 1);
        for i in 1..high.len() {
            let hl = high[i] - low[i];
            let hc = (high[i] - close[i - 1]).abs();
            let lc = (low[i] - close[i - 1]).abs();
            tr_values.push(hl.max(hc).max(lc));
        }

        // First ATR = SMA of TR
        let initial_atr: f64 = tr_values[..self.period.min(tr_values.len())].iter().sum::<f64>()
            / self.period.min(tr_values.len()) as f64;

        let mut atr_values = Vec::with_capacity(tr_values.len());
        atr_values.push(initial_atr);

        for i in self.period..tr_values.len() {
            let atr = (atr_values.last().unwrap() * (self.period as f64 - 1.0) + tr_values[i])
                / self.period as f64;
            atr_values.push(atr);
        }

        Ok(atr_values)
    }
}
