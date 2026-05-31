use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Mfi {
    pub period: usize,
}

impl Mfi {
    pub fn new(period: usize) -> Self { Self { period } }
}

impl Indicator for Mfi {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // (high, low, close) — no volume
    type Output = Vec<f64>;

    fn name(&self) -> &'static str { "MFI (volume required)" }

    fn calculate(&self, _input: &Self::Input) -> Result<Self::Output> {
        Err(Error::Data("MFI requires volume data — use MfiFull with (high, low, close, volume) input".into()))
    }
}
