use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

pub struct Adx {
    pub period: usize,
}

impl Adx {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Adx {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = Vec<f64>;

    fn name(&self) -> &'static str {
        "ADX"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.period + 1 {
            return Err(Error::Data("Insufficient data for ADX".into()));
        }

        // True Range
        let mut tr = vec![0.0; n];
        let mut plus_dm = vec![0.0; n];
        let mut minus_dm = vec![0.0; n];

        for i in 1..n {
            let hl = high[i] - low[i];
            let hc = (high[i] - close[i - 1]).abs();
            let lc = (low[i] - close[i - 1]).abs();
            tr[i] = hl.max(hc).max(lc);

            let up_move = high[i] - high[i - 1];
            let down_move = low[i - 1] - low[i];

            plus_dm[i] = if up_move > down_move && up_move > 0.0 { up_move } else { 0.0 };
            minus_dm[i] = if down_move > up_move && down_move > 0.0 { down_move } else { 0.0 };
        }

        // Smoothed ATR, +DI, -DI (Wilder's method: modified EMA)
        let mut atr = vec![0.0; n];
        let mut plus_di = vec![0.0; n];
        let mut minus_di = vec![0.0; n];
        let mut dx = vec![0.0; n];

        let sum_tr: f64 = tr[1..=self.period].iter().sum();
        let sum_pdm: f64 = plus_dm[1..=self.period].iter().sum();
        let sum_mdm: f64 = minus_dm[1..=self.period].iter().sum();

        atr[self.period] = sum_tr / self.period as f64;
        plus_di[self.period] = sum_pdm / sum_tr * 100.0;
        minus_di[self.period] = sum_mdm / sum_tr * 100.0;
        let di_sum = plus_di[self.period] + minus_di[self.period];
        dx[self.period] = if di_sum != 0.0 {
            (plus_di[self.period] - minus_di[self.period]).abs() / di_sum * 100.0
        } else { 0.0 };

        for i in self.period + 1..n {
            atr[i] = (atr[i - 1] * (self.period as f64 - 1.0) + tr[i]) / self.period as f64;
            let s_pdm = (plus_dm[i - 1] * (self.period as f64 - 1.0) + plus_dm[i]) / self.period as f64;
            let s_mdm = (minus_dm[i - 1] * (self.period as f64 - 1.0) + minus_dm[i]) / self.period as f64;

            plus_di[i] = if atr[i] != 0.0 { s_pdm / atr[i] * 100.0 } else { 0.0 };
            minus_di[i] = if atr[i] != 0.0 { s_mdm / atr[i] * 100.0 } else { 0.0 };

            let di_sum = plus_di[i] + minus_di[i];
            dx[i] = if di_sum != 0.0 {
                (plus_di[i] - minus_di[i]).abs() / di_sum * 100.0
            } else { 0.0 };
        }

        // ADX = smoothed DX
        let mut adx = vec![0.0; n];
        let sum_dx: f64 = dx[self.period..=self.period * 2 - 1].iter().sum();
        adx[self.period * 2 - 1] = sum_dx / self.period as f64;

        for i in (self.period * 2)..n {
            adx[i] = (adx[i - 1] * (self.period as f64 - 1.0) + dx[i]) / self.period as f64;
        }

        // Return only the valid ADX values (n - 2*period + 1 values)
        let start = self.period * 2 - 1;
        Ok(adx[start..].to_vec())
    }
}
