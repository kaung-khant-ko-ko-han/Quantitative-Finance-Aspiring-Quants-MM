// Full MFI requires volume — use MfiFull which accepts 4-tuple
use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct MfiFull {
    pub period: usize,
}

impl MfiFull {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for MfiFull {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close, volume
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "MFI"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close, volume) = input;
        let n = high.len().min(low.len()).min(close.len()).min(volume.len());
        if n < self.period + 1 {
            return Err(Error::Data("Insufficient data".into()));
        }

        let tp: Vec<f64> = (0..n).map(|i| (high[i] + low[i] + close[i]) / 3.0).collect();
        let mut raw_mf = Vec::with_capacity(n);
        raw_mf.push(0.0);
        for i in 1..n {
            raw_mf.push(tp[i] * volume[i]);
        }

        let mut result = Vec::with_capacity(n - self.period);
        for i in self.period..n {
            let mut pos_mf = 0.0;
            let mut neg_mf = 0.0;
            let start = i - self.period + 1;
            for j in start..=i {
                if tp[j] > tp[j - 1] {
                    pos_mf += raw_mf[j];
                } else {
                    neg_mf += raw_mf[j];
                }
            }
            let mfr = if neg_mf != 0.0 { pos_mf / neg_mf } else { 100.0 };
            let mfi = 100.0 - (100.0 / (1.0 + mfr));
            result.push(mfi);
        }
        Ok(result)
    }
}
