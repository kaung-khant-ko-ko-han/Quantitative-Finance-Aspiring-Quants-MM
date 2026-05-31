use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct CumulativeDelta;

impl CumulativeDelta {
    pub fn new() -> Self { Self }
}

impl Indicator for CumulativeDelta {
    type Input = Vec<f64>; // delta values (buy - sell volume per bar)
    type Output = Vec<f64>;

    fn name(&self) -> &'static str { "Cumulative Delta" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.is_empty() { return Err(Error::Data("Empty data".into())); }
        let mut result = Vec::with_capacity(input.len());
        let mut cum = 0.0;
        for &d in input {
            cum += d;
            result.push(cum);
        }
        Ok(result)
    }
}
