use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SuperTrendOutput {
    pub trend: Vec<f64>,         // upper or lower band value
    pub direction: Vec<bool>,    // true = bullish, false = bearish
}

pub struct SuperTrend {
    pub period: usize,
    pub multiplier: f64,
}

impl SuperTrend {
    pub fn new(period: usize, multiplier: f64) -> Self {
        Self { period, multiplier }
    }
}

impl Indicator for SuperTrend {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = SuperTrendOutput;

    fn name(&self) -> &'static str {
        "SuperTrend"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.period + 1 {
            return Err(Error::Data("Insufficient data for SuperTrend".into()));
        }

        // Calculate ATR first
        let mut tr = Vec::with_capacity(n);
        tr.push(high[0] - low[0]);
        for i in 1..n {
            let hl = high[i] - low[i];
            let hc = (high[i] - close[i - 1]).abs();
            let lc = (low[i] - close[i - 1]).abs();
            tr.push(hl.max(hc).max(lc));
        }

        let mut atr = Vec::with_capacity(n);
        let sum: f64 = tr[..self.period].iter().sum();
        atr.push(sum / self.period as f64);
        for i in self.period..n {
            let val = (atr.last().unwrap() * (self.period as f64 - 1.0) + tr[i]) / self.period as f64;
            atr.push(val);
        }

        let mut trend = vec![0.0; n];
        let mut direction = vec![true; n]; // default bullish
        let mut upper = vec![0.0; n];
        let mut lower = vec![0.0; n];

        for i in self.period..n {
            let mid = (high[i] + low[i]) / 2.0;
            let atr_i = atr[i - self.period];

            let basic_upper = mid + self.multiplier * atr_i;
            let basic_lower = mid - self.multiplier * atr_i;

            upper[i] = if basic_upper < upper[i - 1] || close[i - 1] > upper[i - 1] {
                basic_upper
            } else {
                upper[i - 1]
            };

            lower[i] = if basic_lower > lower[i - 1] || close[i - 1] < lower[i - 1] {
                basic_lower
            } else {
                lower[i - 1]
            };

            if direction[i - 1] {
                trend[i] = lower[i];
                if close[i] <= upper[i] {
                    direction[i] = true;
                } else {
                    direction[i] = false;
                    trend[i] = upper[i];
                }
            } else {
                trend[i] = upper[i];
                if close[i] >= lower[i] {
                    direction[i] = false;
                } else {
                    direction[i] = true;
                    trend[i] = lower[i];
                }
            }
        }

        Ok(SuperTrendOutput { trend, direction })
    }
}
