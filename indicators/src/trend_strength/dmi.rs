use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DmiOutput {
    pub plus_di: Vec<f64>,
    pub minus_di: Vec<f64>,
    pub adx: Vec<f64>,
}

pub struct Dmi {
    pub period: usize,
}

impl Dmi {
    pub fn new(period: usize) -> Self {
        Self { period }
    }
}

impl Indicator for Dmi {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, close
    type Output = DmiOutput;

    fn name(&self) -> &'static str {
        "DMI"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, close) = input;
        let n = high.len().min(low.len()).min(close.len());
        if n < self.period * 2 {
            return Err(Error::Data("Insufficient data for DMI".into()));
        }

        let mut tr = vec![0.0; n];
        let mut plus_dm = vec![0.0; n];
        let mut minus_dm = vec![0.0; n];

        for i in 1..n {
            tr[i] = (high[i] - low[i]).max((high[i] - close[i-1]).abs()).max((low[i] - close[i-1]).abs());
            let up = high[i] - high[i-1];
            let down = low[i-1] - low[i];
            plus_dm[i] = if up > down && up > 0.0 { up } else { 0.0 };
            minus_dm[i] = if down > up && down > 0.0 { down } else { 0.0 };
        }

        let mut atr = vec![0.0; n];
        let mut plus_di = vec![0.0; n];
        let mut minus_di = vec![0.0; n];
        let mut dx = vec![0.0; n];

        atr[self.period] = tr[1..=self.period].iter().sum::<f64>() / self.period as f64;
        let sm_pdm = plus_dm[1..=self.period].iter().sum::<f64>() / self.period as f64;
        let sm_mdm = minus_dm[1..=self.period].iter().sum::<f64>() / self.period as f64;
        plus_di[self.period] = if atr[self.period] != 0.0 { sm_pdm / atr[self.period] * 100.0 } else { 0.0 };
        minus_di[self.period] = if atr[self.period] != 0.0 { sm_mdm / atr[self.period] * 100.0 } else { 0.0 };

        for i in self.period + 1..n {
            atr[i] = (atr[i-1] * (self.period as f64 - 1.0) + tr[i]) / self.period as f64;
            let s_pdm = (sm_pdm * (self.period as f64 - 1.0) + plus_dm[i]) / self.period as f64;
            let s_mdm = (sm_mdm * (self.period as f64 - 1.0) + minus_dm[i]) / self.period as f64;
            plus_di[i] = if atr[i] != 0.0 { s_pdm / atr[i] * 100.0 } else { 0.0 };
            minus_di[i] = if atr[i] != 0.0 { s_mdm / atr[i] * 100.0 } else { 0.0 };

            let s = plus_di[i] + minus_di[i];
            dx[i] = if s != 0.0 { (plus_di[i] - minus_di[i]).abs() / s * 100.0 } else { 0.0 };
        }

        let mut adx = vec![0.0; n];
        let dx_sum: f64 = dx[self.period..=self.period*2-1].iter().sum();
        adx[self.period*2-1] = dx_sum / self.period as f64;
        for i in self.period*2..n {
            adx[i] = (adx[i-1] * (self.period as f64 - 1.0) + dx[i]) / self.period as f64;
        }

        let start = self.period;
        Ok(DmiOutput {
            plus_di: plus_di[start..].to_vec(),
            minus_di: minus_di[start..].to_vec(),
            adx: adx[self.period*2-1..].to_vec(),
        })
    }
}
