use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};
use crate::trend::Ema;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ElderRayOutput {
    pub bull_power: Vec<f64>,
    pub bear_power: Vec<f64>,
}

pub struct ElderRay {
    pub period: usize,
}

impl ElderRay {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for ElderRay {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = ElderRayOutput;

    fn name(&self) -> &'static str {
        "Elder Ray"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.period {
            return Err(Error::Data("Insufficient data".into()));
        }

        let ema = Ema::new(self.period).calculate(close)?;
        let offset = n - ema.len();

        let bull_power: Vec<f64> = high.iter().skip(offset).zip(ema.iter()).map(|(h, e)| h - e).collect();
        let bear_power: Vec<f64> = low.iter().skip(offset).zip(ema.iter()).map(|(l, e)| l - e).collect();

        Ok(ElderRayOutput { bull_power, bear_power })
    }
}
