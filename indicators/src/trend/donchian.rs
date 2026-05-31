use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DonchianOutput {
    pub upper: Vec<f64>,
    pub middle: Vec<f64>,
    pub lower: Vec<f64>,
    pub width: Vec<f64>,
}

pub struct DonchianChannel {
    pub period: usize,
}

impl DonchianChannel {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for DonchianChannel {
    type Input = (Vec<f64>, Vec<f64>); // high, low
    type Output = DonchianOutput;

    fn name(&self) -> &'static str {
        "Donchian Channel"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low) = input;
        let n = high.len().min(low.len());
        if n < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }

        let mut upper = Vec::with_capacity(n - self.period + 1);
        let mut lower = Vec::with_capacity(n - self.period + 1);
        let mut middle = Vec::with_capacity(n - self.period + 1);
        let mut width = Vec::with_capacity(n - self.period + 1);

        for i in self.period - 1..n {
            let start = i + 1 - self.period;
            let u = high[start..=i].iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let l = low[start..=i].iter().cloned().fold(f64::INFINITY, f64::min);
            upper.push(u);
            lower.push(l);
            let mid = (u + l) / 2.0;
            middle.push(mid);
            width.push(u - l);
        }

        Ok(DonchianOutput { upper, middle, lower, width })
    }
}
