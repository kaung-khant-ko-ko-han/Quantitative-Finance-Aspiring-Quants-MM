use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct TrueRange;

impl TrueRange {
    pub fn new() -> Self { Self }
}

impl Indicator for TrueRange {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>);
    type Output = Vec<f64>;

    fn name(&self) -> &'static str { "True Range" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < 2 { return Err(Error::Data("Insufficient data".into())); }
        let mut tr = Vec::with_capacity(n - 1);
        for i in 1..n {
            tr.push((high[i]-low[i]).max((high[i]-close[i-1]).abs()).max((low[i]-close[i-1]).abs()));
        }
        Ok(tr)
    }
}
