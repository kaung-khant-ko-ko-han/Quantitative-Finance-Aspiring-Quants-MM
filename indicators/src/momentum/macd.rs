use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result};

use crate::trend::Ema;

pub struct Macd {
    pub fast_period: usize,
    pub slow_period: usize,
    pub signal_period: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MacdOutput {
    pub macd_line: Vec<f64>,
    pub signal_line: Vec<f64>,
    pub histogram: Vec<f64>,
}

impl Macd {
    pub fn new(fast: usize, slow: usize, signal: usize) -> Self {
        Self { fast_period: fast, slow_period: slow, signal_period: signal }
    }
}

impl Indicator for Macd {
    type Input = Vec<f64>;
    type Output = MacdOutput;

    fn name(&self) -> &'static str {
        "MACD"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let fast_ema = Ema::new(self.fast_period).calculate(input)?;
        let slow_ema = Ema::new(self.slow_period).calculate(input)?;

        // Align lengths (both start from their period, we need common suffix)
        let offset = self.slow_period - self.fast_period;
        let macd_line: Vec<f64> = fast_ema.iter()
            .skip(offset)
            .zip(slow_ema.iter())
            .map(|(f, s)| f - s)
            .collect();

        let signal_ema = Ema::new(self.signal_period).calculate(&macd_line)?;

        // Histogram = MACD line - Signal line
        let signal_offset = macd_line.len() - signal_ema.len();
        let histogram: Vec<f64> = macd_line.iter()
            .skip(signal_offset)
            .zip(signal_ema.iter())
            .map(|(m, s)| m - s)
            .collect();

        Ok(MacdOutput {
            macd_line,
            signal_line: signal_ema,
            histogram,
        })
    }
}
