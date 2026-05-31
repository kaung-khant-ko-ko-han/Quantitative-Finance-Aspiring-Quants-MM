use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LiquidityZoneOutput {
    pub resistance: Vec<(f64, f64)>, // (price, strength)
    pub support: Vec<(f64, f64)>,
}

pub struct LiquidityZones {
    pub lookback: usize,
    pub min_touches: usize,
}

impl LiquidityZones {
    pub fn new() -> Self { Self { lookback: 20, min_touches: 2 } }
}

impl Indicator for LiquidityZones {
    type Input = (Vec<f64>, Vec<f64>); // high, low
    type Output = LiquidityZoneOutput;

    fn name(&self) -> &'static str { "Liquidity Zones" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low) = input;
        let n = high.len().min(low.len());
        if n < self.lookback { return Err(Error::Data("Insufficient data".into())); }

        // Detect swing highs: a point higher than both neighbors within a window
        let mut swing_highs: Vec<(usize, f64)> = Vec::new();
        let mut swing_lows: Vec<(usize, f64)> = Vec::new();
        let half = self.lookback / 2;

        for i in half..n - half {
            let window_start = i - half;
            let window_end = i + half;

            let is_swing_high = (window_start..=window_end)
                .filter(|&j| j != i)
                .all(|j| high[i] > high[j]);
            if is_swing_high {
                swing_highs.push((i, high[i]));
            }

            let is_swing_low = (window_start..=window_end)
                .filter(|&j| j != i)
                .all(|j| low[i] < low[j]);
            if is_swing_low {
                swing_lows.push((i, low[i]));
            }
        }

        // Cluster nearby swing points into zones
        let resistance = Self::cluster(swing_highs);
        let support = Self::cluster(swing_lows);

        Ok(LiquidityZoneOutput { resistance, support })
    }
}

impl LiquidityZones {
    fn cluster(points: Vec<(usize, f64)>) -> Vec<(f64, f64)> {
        if points.is_empty() { return vec![]; }

        let mut sorted = points.clone();
        sorted.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

        let mut zones: Vec<(f64, Vec<(usize, f64)>)> = Vec::new();
        let threshold = (sorted.last().unwrap().1 - sorted.first().unwrap().1).abs() * 0.02; // 2% cluster

        for point in sorted {
            if let Some(last_zone) = zones.last_mut() {
                if (point.1 - last_zone.0).abs() / last_zone.0.max(0.01) <= threshold {
                    last_zone.1.push(point);
                    last_zone.0 = last_zone.1.iter().map(|(_, p)| p).sum::<f64>() / last_zone.1.len() as f64;
                    continue;
                }
            }
            zones.push((point.1, vec![point]));
        }

        zones.into_iter()
            .map(|(price, pts)| (price, pts.len() as f64))
            .filter(|(_, strength)| *strength >= 1.0)
            .collect()
    }
}
