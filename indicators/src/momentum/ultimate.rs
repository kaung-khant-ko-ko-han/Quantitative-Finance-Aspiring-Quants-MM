use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UltimateOscillatorOutput {
    pub uo: Vec<f64>,
}

pub struct UltimateOscillator;

impl UltimateOscillator {
    pub fn new() -> Self {
        Self
    }
}

impl Indicator for UltimateOscillator {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = UltimateOscillatorOutput;

    fn name(&self) -> &'static str {
        "Ultimate Oscillator"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < 15 {
            return Err(Error::Data("Insufficient data (need 15+)".into()));
        }

        let periods = [7, 14, 28];
        let weights = [4.0, 2.0, 1.0];

        let mut buying_pressure = Vec::with_capacity(n - 1);
        let mut true_range = Vec::with_capacity(n - 1);

        for i in 1..n {
            let bp = close[i] - (low[i].min(close[i - 1]));
            let tr = (high[i] - low[i]).max((high[i] - close[i - 1]).abs()).max((low[i] - close[i - 1]).abs());
            buying_pressure.push(bp.max(0.0));
            true_range.push(tr);
        }

        let mut uo = Vec::new();
        for i in 28..n {  // UO needs 28 bars
            let mut numerator = 0.0;
            let mut denominator = 0.0;
            for (j, &p) in periods.iter().enumerate() {
                let start = i - p;
                let bp_sum: f64 = buying_pressure[start..i].iter().sum();
                let tr_sum: f64 = true_range[start..i].iter().sum();
                let avg = if tr_sum != 0.0 { bp_sum / tr_sum } else { 0.5 };
                numerator += avg * weights[j];
                denominator += weights[j];
            }
            uo.push(if denominator != 0.0 { numerator / denominator * 100.0 } else { 50.0 });
        }

        Ok(UltimateOscillatorOutput { uo })
    }
}
