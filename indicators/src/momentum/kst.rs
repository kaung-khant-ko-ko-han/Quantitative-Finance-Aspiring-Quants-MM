use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Kst {
    pub roc_periods: [usize; 4],
    pub sma_periods: [usize; 4],
    pub signal_period: usize,
}

impl Kst {
    pub fn new() -> Self {
        Self {
            roc_periods: [10, 15, 20, 30],
            sma_periods: [10, 10, 10, 15],
            signal_period: 9,
        }
    }
}

impl Indicator for Kst {
    type Input = Vec<f64>;
    type Output = (Vec<f64>, Vec<f64>); // KST line, signal line

    fn name(&self) -> &'static str {
        "KST"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < self.roc_periods[3] + self.sma_periods[3] {
            return Err(Error::Data("Insufficient data for KST".into()));
        }

        let mut roc_values: [Vec<f64>; 4] = [vec![], vec![], vec![], vec![]];
        // Calculate ROC for each period
        for (j, &roc_p) in self.roc_periods.iter().enumerate() {
            let mut roc = Vec::new();
            for i in roc_p..input.len() {
                let r = if input[i - roc_p] != 0.0 { (input[i] - input[i - roc_p]) / input[i - roc_p] * 100.0 } else { 0.0 };
                roc.push(r);
            }
            roc_values[j] = roc;
        }

        // Apply SMA to each ROC
        let mut sma_values: [Vec<f64>; 4] = [vec![], vec![], vec![], vec![]];
        let mut min_len = usize::MAX;
        for (j, &sma_p) in self.sma_periods.iter().enumerate() {
            let mut sma = Vec::new();
            for i in sma_p - 1..roc_values[j].len() {
                let sum: f64 = roc_values[j][(i + 1 - sma_p)..=i].iter().sum();
                sma.push(sum / sma_p as f64);
            }
            min_len = min_len.min(sma.len());
            sma_values[j] = sma;
        }

        // KST = RCMA1 + RCMA2*2 + RCMA3*3 + RCMA4*4 (default weights)
        let weights = [1.0, 2.0, 3.0, 4.0];
        let mut kst_line = Vec::with_capacity(min_len);
        let offset0 = sma_values[0].len() - min_len;
        let offset1 = sma_values[1].len() - min_len;
        let offset2 = sma_values[2].len() - min_len;
        let offset3 = sma_values[3].len() - min_len;

        for i in 0..min_len {
            let val = sma_values[0][i + offset0] * weights[0]
                    + sma_values[1][i + offset1] * weights[1]
                    + sma_values[2][i + offset2] * weights[2]
                    + sma_values[3][i + offset3] * weights[3];
            kst_line.push(val);
        }

        // Signal line = SMA of KST
        if kst_line.len() < self.signal_period {
            return Ok((kst_line, vec![]));
        }
        let mut signal = Vec::with_capacity(kst_line.len() - self.signal_period + 1);
        for i in self.signal_period - 1..kst_line.len() {
            let sum: f64 = kst_line[(i + 1 - self.signal_period)..=i].iter().sum();
            signal.push(sum / self.signal_period as f64);
        }

        let sig_offset = kst_line.len() - signal.len();
        Ok((kst_line[sig_offset..].to_vec(), signal))
    }
}
