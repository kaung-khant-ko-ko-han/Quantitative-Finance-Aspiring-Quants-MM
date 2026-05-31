// Moving Average helpers: ribbon, cross detection

use qrsdk_core::error::Result;

#[derive(Debug, Clone)]
pub struct MACrossSignal {
    pub fast: f64,
    pub slow: f64,
    pub bullish_cross: bool,
    pub bearish_cross: bool,
}

pub fn detect_cross(fast: &[f64], slow: &[f64]) -> Result<Vec<Option<MACrossSignal>>> {
    let min_len = fast.len().min(slow.len());
    if min_len < 2 {
        return Ok(vec![]);
    }
    let mut signals = Vec::with_capacity(min_len);
    for i in 1..min_len {
        let prev_fast = fast[i - 1];
        let prev_slow = slow[i - 1];
        let curr_fast = fast[i];
        let curr_slow = slow[i];

        let signal = if prev_fast <= prev_slow && curr_fast > curr_slow {
            Some(MACrossSignal {
                fast: curr_fast, slow: curr_slow,
                bullish_cross: true, bearish_cross: false,
            })
        } else if prev_fast >= prev_slow && curr_fast < curr_slow {
            Some(MACrossSignal {
                fast: curr_fast, slow: curr_slow,
                bullish_cross: false, bearish_cross: true,
            })
        } else {
            None
        };
        signals.push(signal);
    }
    Ok(signals)
}
