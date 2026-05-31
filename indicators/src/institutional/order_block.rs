use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OrderBlockOutput {
    pub bullish_blocks: Vec<(usize, f64, f64)>,
    pub bearish_blocks: Vec<(usize, f64, f64)>,
}

pub struct OrderBlock;

impl OrderBlock {
    pub fn new() -> Self { Self }
}

impl Indicator for OrderBlock {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // open, high, low, close
    type Output = OrderBlockOutput;

    fn name(&self) -> &'static str { "Order Block" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (open, high, low) = input;
        let n = open.len().min(high.len()).min(low.len());
        let mut bullish = Vec::new();
        let mut bearish = Vec::new();

        for i in 1..n {
            if high[i] < low[i - 1] {
                // Bearish order block (previous candle)
                bearish.push((i - 1, high[i - 1], low[i - 1]));
            }
            if low[i] > high[i - 1] {
                // Bullish order block (previous candle)
                bullish.push((i - 1, low[i - 1], high[i - 1]));
            }
        }
        Ok(OrderBlockOutput { bullish_blocks: bullish, bearish_blocks: bearish })
    }
}
