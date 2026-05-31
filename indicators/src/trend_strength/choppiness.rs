use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct ChoppinessIndex {
    pub period: usize,
}

impl ChoppinessIndex {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for ChoppinessIndex {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "Choppiness Index"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }

        let mut tr = Vec::with_capacity(n);
        tr.push(high[0] - low[0]);
        for i in 1..n {
            tr.push((high[i] - low[i]).max((high[i] - close[i-1]).abs()).max((low[i] - close[i-1]).abs()));
        }

        let mut result = Vec::new();

        for i in self.period - 1..n {
            let start = i + 1 - self.period;
            let h_max = high[start..=i].iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let l_min = low[start..=i].iter().cloned().fold(f64::INFINITY, f64::min);
            let tr_sum: f64 = tr[start..=i].iter().sum();

            let range = h_max - l_min;
            let ci = if range != 0.0 && tr_sum != 0.0 {
                100.0 * (tr_sum.ln() - (range).ln()) / (self.period as f64).ln()
            } else {
                50.0
            };
            result.push(ci.clamp(0.0, 100.0));
        }

        Ok(result)
    }
}
