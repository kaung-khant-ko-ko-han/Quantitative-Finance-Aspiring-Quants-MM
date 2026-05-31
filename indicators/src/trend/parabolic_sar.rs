use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct ParabolicSar {
    pub acceleration: f64,
    pub max_acceleration: f64,
    pub acceleration_step: f64,
}

impl ParabolicSar {
    pub fn new() -> Self {
        Self {
            acceleration: 0.02,
            max_acceleration: 0.20,
            acceleration_step: 0.02,
        }
    }

    pub fn with_params(accel: f64, max_accel: f64, step: f64) -> Self {
        Self {
            acceleration: accel,
            max_acceleration: max_accel,
            acceleration_step: step,
        }
    }
}

impl Indicator for ParabolicSar {
    type Input = (Vec<f64>, Vec<f64>); // high, low
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "Parabolic SAR"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low) = input;
        let n = high.len().min(low.len());
        if n < 2 {
            return Err(Error::Data("Insufficient data for Parabolic SAR".into()));
        }

        let mut sar = vec![0.0; n];
        let mut ep: f64;  // extreme point
        let mut af = self.acceleration;
        let mut is_up: bool;

        // Determine initial trend
        if high[0] > high[1] {
            is_up = true;
            sar[0] = low[0].min(low[1]);
            ep = high[0].max(high[1]);
        } else {
            is_up = false;
            sar[0] = high[0].max(high[1]);
            ep = low[0].min(low[1]);
        }

        for i in 1..n {
            sar[i] = sar[i - 1] + af * (ep - sar[i - 1]);

            if is_up {
                // SAR cannot be above the prior two lows
                sar[i] = sar[i].min(low[i - 1]).min(if i > 1 { low[i - 2] } else { low[i - 1] });

                if high[i] > ep {
                    ep = high[i];
                    af = (af + self.acceleration_step).min(self.max_acceleration);
                }

                if low[i] < sar[i] {
                    // Reversal to downtrend
                    is_up = false;
                    sar[i] = ep;
                    ep = low[i];
                    af = self.acceleration;
                }
            } else {
                // SAR cannot be below the prior two highs
                sar[i] = sar[i].max(high[i - 1]).max(if i > 1 { high[i - 2] } else { high[i - 1] });

                if low[i] < ep {
                    ep = low[i];
                    af = (af + self.acceleration_step).min(self.max_acceleration);
                }

                if high[i] > sar[i] {
                    // Reversal to uptrend
                    is_up = true;
                    sar[i] = ep;
                    ep = high[i];
                    af = self.acceleration;
                }
            }
        }

        Ok(sar)
    }
}
