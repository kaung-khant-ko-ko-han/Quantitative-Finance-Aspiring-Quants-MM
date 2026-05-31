use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FvgSignal {
    pub bullish: Vec<(usize, f64, f64)>, // (index, gap_top, gap_bottom)
    pub bearish: Vec<(usize, f64, f64)>,
}

pub struct FairValueGap {
    pub lookback: usize,
}

impl FairValueGap {
    pub fn new() -> Self { Self { lookback: 3 } }
}

impl Indicator for FairValueGap {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // open, high, low
    type Output = FvgSignal;

    fn name(&self) -> &'static str { "FVG" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (open, high, low) = input;
        let n = open.len().min(high.len()).min(low.len());
        let mut bullish = Vec::new();
        let mut bearish = Vec::new();

        for i in 2..n {
            // Bullish FVG: current low > prev high (gap up)
            if low[i] > high[i - 1] {
                bullish.push((i, low[i], high[i - 1]));
            }
            // Bearish FVG: current high < prev low (gap down)
            if high[i] < low[i - 1] {
                bearish.push((i, low[i - 1], high[i]));
            }
        }
        Ok(FvgSignal { bullish, bearish })
    }
}
