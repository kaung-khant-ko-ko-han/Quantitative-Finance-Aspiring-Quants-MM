use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct VolumeProfileOutput {
    pub poc: f64,
    pub vah: f64,
    pub val: f64,
    pub value_area: f64,
}

pub struct VolumeProfile {
    pub num_bins: usize,
    pub value_area_pct: f64,
}

impl VolumeProfile {
    pub fn new() -> Self { Self { num_bins: 12, value_area_pct: 0.70 } }
}

impl Indicator for VolumeProfile {
    type Input = (Vec<f64>, Vec<f64>, Vec<f64>); // high, low, volume
    type Output = VolumeProfileOutput;

    fn name(&self) -> &'static str { "Volume Profile" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low, volume) = input;
        let n = high.len().min(low.len()).min(volume.len());
        if n == 0 { return Err(Error::Data("Empty data".into())); }

        let min_price = low.iter().cloned().fold(f64::INFINITY, f64::min);
        let max_price = high.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let bin_size = (max_price - min_price) / self.num_bins as f64;

        if bin_size == 0.0 {
            return Ok(VolumeProfileOutput { poc: min_price, vah: max_price, val: min_price, value_area: 0.0 });
        }

        let mut bins = vec![0.0; self.num_bins];
        let mut total_vol = 0.0;
        for i in 0..n {
            for b in 0..self.num_bins as usize {
                let bin_low = min_price + b as f64 * bin_size;
                let bin_high = bin_low + bin_size;
                if low[i] <= bin_high && high[i] >= bin_low {
                    let overlap = (high[i].min(bin_high) - low[i].max(bin_low)).max(0.0);
                    let alloc = volume[i] * (overlap / (high[i] - low[i]));
                    bins[b] += alloc;
                    total_vol += alloc;
                }
            }
        }

        // POC = bin with highest volume
        let poc_bin = bins.iter().enumerate().max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap()).map(|(i, _)| i).unwrap_or(0);
        let poc = min_price + (poc_bin as f64 + 0.5) * bin_size;

        // Value Area = bins around POC that contain value_area_pct of volume
        let target_vol = total_vol * self.value_area_pct;
        let mut cum = bins[poc_bin];
        let mut lower = poc_bin;
        let mut upper = poc_bin;

        while cum < target_vol && (lower > 0 || upper < self.num_bins - 1) {
            let down = if lower > 0 { Some((lower - 1, bins[lower - 1])) } else { None };
            let up = if upper < self.num_bins - 1 { Some((upper + 1, bins[upper + 1])) } else { None };
            if let Some((next, vol)) = up {
                if vol >= down.map(|(_, v)| v).unwrap_or(f64::NEG_INFINITY) {
                    cum += vol;
                    upper = next;
                }
            }
            if let Some((next, vol)) = down {
                if cum < target_vol {
                    cum += vol;
                    lower = next;
                }
            }
        }

        let vah = min_price + (upper as f64 + 1.0) * bin_size;
        let val = min_price + lower as f64 * bin_size;

        Ok(VolumeProfileOutput { poc, vah, val, value_area: vah - val })
    }
}
