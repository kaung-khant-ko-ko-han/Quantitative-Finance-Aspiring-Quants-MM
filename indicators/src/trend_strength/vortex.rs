use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct VortexOutput {
    pub vi_plus: Vec<f64>,
    pub vi_minus: Vec<f64>,
}

pub struct Vortex {
    pub period: usize,
}

impl Vortex {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Vortex {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = VortexOutput;

    fn name(&self) -> &'static str {
        "Vortex"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.period + 1 {
            return Err(Error::Data("Insufficient data".into()));
        }

        let mut vm_plus = Vec::with_capacity(n);
        let mut vm_minus = Vec::with_capacity(n);
        let mut tr = Vec::with_capacity(n);

        vm_plus.push(0.0);
        vm_minus.push(0.0);
        tr.push(0.0);

        for i in 1..n {
            vm_plus.push((high[i] - low[i - 1]).abs());
            vm_minus.push((low[i] - high[i - 1]).abs());
            tr.push((high[i] - low[i]).max((high[i] - close[i - 1]).abs()).max((low[i] - close[i - 1]).abs()));
        }

        let mut vi_plus = Vec::new();
        let mut vi_minus = Vec::new();

        for i in self.period..n {
            let sum_vp: f64 = vm_plus[(i + 1 - self.period)..=i].iter().sum();
            let sum_vm: f64 = vm_minus[(i + 1 - self.period)..=i].iter().sum();
            let sum_tr: f64 = tr[(i + 1 - self.period)..=i].iter().sum();
            vi_plus.push(if sum_tr != 0.0 { sum_vp / sum_tr } else { 0.0 });
            vi_minus.push(if sum_tr != 0.0 { sum_vm / sum_tr } else { 0.0 });
        }

        Ok(VortexOutput { vi_plus, vi_minus })
    }
}
