use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StochasticOutput {
    pub k: Vec<f64>,
    pub d: Vec<f64>,
}

pub struct Stochastic {
    pub k_period: usize,
    pub k_smoothing: usize,
    pub d_period: usize,
}

impl Stochastic {
    pub fn new(k_period: usize, d_period: usize) -> Self {
        Self { k_period, k_smoothing: 1, d_period }
    }
}

impl Indicator for Stochastic {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = StochasticOutput;

    fn name(&self) -> &'static str {
        "Stochastic"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.k_period + self.d_period {
            return Err(Error::Data("Insufficient data".into()));
        }

        let mut raw_k = Vec::with_capacity(n - self.k_period + 1);
        for i in self.k_period - 1..n {
            let start = i + 1 - self.k_period;
            let hh = high[start..=i].iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let ll = low[start..=i].iter().cloned().fold(f64::INFINITY, f64::min);
            let k = if hh != ll { (close[i] - ll) / (hh - ll) * 100.0 } else { 50.0 };
            raw_k.push(k);
        }

        // Smooth K if k_smoothing > 1
        let k_line = if self.k_smoothing > 1 {
            let mut smoothed = Vec::new();
            for i in self.k_smoothing - 1..raw_k.len() {
                let start_r = i + 1 - self.k_smoothing;
                let avg: f64 = raw_k[start_r..=i].iter().sum::<f64>() / self.k_smoothing as f64;
                smoothed.push(avg);
            }
            smoothed
        } else {
            raw_k.clone()
        };

        // D line = SMA of K
        let mut d_line = Vec::new();
        for i in self.d_period - 1..k_line.len() {
            let start = i + 1 - self.d_period;
            let avg: f64 = k_line[start..=i].iter().sum::<f64>() / self.d_period as f64;
            d_line.push(avg);
        }

        let d_offset = k_line.len() - d_line.len();
        let k_trimmed: Vec<f64> = k_line[d_offset..].to_vec();

        Ok(StochasticOutput { k: k_trimmed, d: d_line })
    }
}
