use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};
use crate::trend::Ema;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GmmaOutput {
    pub short_term: Vec<f64>,   // Average of fast EMAs
    pub long_term: Vec<f64>,    // Average of slow EMAs
    pub all_emas: Vec<Vec<f64>>,
}

pub struct Gmma {
    pub short_periods: Vec<usize>,
    pub long_periods: Vec<usize>,
}

impl Gmma {
    pub fn new() -> Self {
        Self {
            short_periods: vec![3, 5, 8, 10, 12, 15],
            long_periods: vec![30, 35, 40, 45, 50, 60],
        }
    }
}

impl Indicator for Gmma {
    type Input = Vec<f64>;
    type Output = GmmaOutput;

    fn name(&self) -> &'static str {
        "GMMA"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        if input.len() < *self.long_periods.last().unwrap_or(&60) {
            return Err(Error::Data("Insufficient data for GMMA".into()));
        }

        let mut all_emas = Vec::new();
        let mut short_sum: Option<Vec<f64>> = None;

        // Determine target alignment length from the longest period used
        let max_period = *self.long_periods.last().unwrap_or(&60);
        let target_len = input.len().saturating_sub(max_period).saturating_add(1);

        for &p in &self.short_periods {
            let ema = Ema::new(p).calculate(input)?;
            let offset = ema.len().saturating_sub(target_len);
            let aligned: Vec<f64> = ema[offset..].to_vec();

            all_emas.push(aligned.clone());

            short_sum = Some(match short_sum {
                None => aligned,
                Some(prev) => prev.iter().zip(aligned.iter()).map(|(a, b)| a + b).collect(),
            });
        }

        let mut long_sum: Option<Vec<f64>> = None;
        for &p in &self.long_periods {
            let ema = Ema::new(p).calculate(input)?;
            let offset = ema.len().saturating_sub(target_len);
            let aligned: Vec<f64> = ema[offset..].to_vec();

            all_emas.push(aligned.clone());

            long_sum = Some(match long_sum {
                None => aligned,
                Some(prev) => prev.iter().zip(aligned.iter()).map(|(a, b)| a + b).collect(),
            });
        }

        let short_avg: Vec<f64> = short_sum.unwrap_or_default()
            .iter().map(|&s| s / self.short_periods.len() as f64).collect();
        let long_avg: Vec<f64> = long_sum.unwrap_or_default()
            .iter().map(|&s| s / self.long_periods.len() as f64).collect();

        Ok(GmmaOutput { short_term: short_avg, long_term: long_avg, all_emas })
    }
}
