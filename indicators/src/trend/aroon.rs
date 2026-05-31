use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AroonOutput {
    pub aroon_up: Vec<f64>,
    pub aroon_down: Vec<f64>,
    pub oscillator: Vec<f64>,
}

pub struct Aroon {
    pub period: usize,
}

impl Aroon {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Aroon {
    type Input = (Vec<f64>, Vec<f64>); // high, low
    type Output = AroonOutput;

    fn name(&self) -> &'static str {
        "Aroon"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low) = input;
        let n = high.len().min(low.len());
        if n < self.period + 1 {
            return Err(Error::Data("Insufficient data".into()));
        }

        let mut aroon_up = Vec::with_capacity(n - self.period);
        let mut aroon_down = Vec::with_capacity(n - self.period);

        for i in self.period..n {
            let start = i - self.period;
            // Find highest high in period
            let max_idx = (start..=i).max_by(|&a, &b| high[a].partial_cmp(&high[b]).unwrap()).unwrap();
            // Find lowest low in period
            let min_idx = (start..=i).min_by(|&a, &b| low[a].partial_cmp(&low[b]).unwrap()).unwrap();

            let up = ((self.period - (i - max_idx)) as f64 / self.period as f64) * 100.0;
            let down = ((self.period - (i - min_idx)) as f64 / self.period as f64) * 100.0;
            aroon_up.push(up);
            aroon_down.push(down);
        }

        let oscillator: Vec<f64> = aroon_up.iter().zip(aroon_down.iter())
            .map(|(u, d)| u - d).collect();

        Ok(AroonOutput { aroon_up, aroon_down, oscillator })
    }
}
