use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct IchimokuOutput {
    pub tenkan_sen: Vec<f64>,       // Conversion line
    pub kijun_sen: Vec<f64>,        // Base line
    pub senkou_span_a: Vec<f64>,    // Leading span A
    pub senkou_span_b: Vec<f64>,    // Leading span B
    pub chikou_span: Vec<f64>,      // Lagging span
    pub cloud_green: Vec<bool>,     // Senkou A > Senkou B
    pub cloud_red: Vec<bool>,       // Senkou B > Senkou A
}

pub struct IchimokuCloud {
    pub tenkan_period: usize,
    pub kijun_period: usize,
    pub senkou_b_period: usize,
    pub displacement: usize,
}

impl IchimokuCloud {
    pub fn new() -> Self {
        Self {
            tenkan_period: 9,
            kijun_period: 26,
            senkou_b_period: 52,
            displacement: 26,
        }
    }

    pub fn with_params(tenkan: usize, kijun: usize, senkou_b: usize, displacement: usize) -> Self {
        Self {
            tenkan_period: tenkan,
            kijun_period: kijun,
            senkou_b_period: senkou_b,
            displacement,
        }
    }

    fn midpoint_high_low(high: &[f64], low: &[f64], start: usize, end: usize) -> f64 {
        let hh = high[start..=end].iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let ll = low[start..=end].iter().cloned().fold(f64::INFINITY, f64::min);
        (hh + ll) / 2.0
    }
}

impl Indicator for IchimokuCloud {
    type Input = (Vec<f64>, Vec<f64>); // high, low
    type Output = IchimokuOutput;

    fn name(&self) -> &'static str {
        "Ichimoku Cloud"
    }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (high, low) = input;
        let n = high.len().min(low.len());
        let required = self.senkou_b_period.max(self.kijun_period).max(self.tenkan_period);
        if n < required {
            return Err(Error::Data(format!(
                "Ichimoku needs {} bars, got {}", required, n
            )));
        }

        // Tenkan-sen (Conversion): (highest high + lowest low)/2 over tenkan_period
        let mut tenkan = Vec::with_capacity(n - self.tenkan_period + 1);
        for i in self.tenkan_period - 1..n {
            tenkan.push(Self::midpoint_high_low(high, low, i + 1 - self.tenkan_period, i));
        }

        // Kijun-sen (Base)
        let mut kijun = Vec::with_capacity(n - self.kijun_period + 1);
        for i in self.kijun_period - 1..n {
            kijun.push(Self::midpoint_high_low(high, low, i + 1 - self.kijun_period, i));
        }

        // Align Tenkan and Kijun (both from their period start)
        // Tenkan starts later (9 bars), Kijun starts later (26 bars)
        // We need to align them to the same time axis
        let tenkan_offset = n - tenkan.len(); // where Tenkan starts in original index
        let kijun_offset = n - kijun.len();   // where Kijun starts in original index

        // For aligned output, we use Kijun's timeline (shorter)
        let aligned_len = kijun.len();
        let tenkan_start = if tenkan.len() >= aligned_len { tenkan.len() - aligned_len } else { 0 };
        let aligned_tenkan: Vec<f64> = tenkan[tenkan_start..].to_vec();
        let aligned_kijun = kijun.clone();

        // Senkou A = (Tenkan + Kijun) / 2, displaced forward
        let mut senkou_a = Vec::with_capacity(aligned_len);
        for i in 0..aligned_len {
            senkou_a.push((aligned_tenkan[i] + aligned_kijun[i]) / 2.0);
        }

        // Senkou B = (highest high + lowest low)/2 over senkou_b_period
        let mut senkou_b = Vec::with_capacity(n - self.senkou_b_period + 1);
        for i in self.senkou_b_period - 1..n {
            senkou_b.push(Self::midpoint_high_low(high, low, i + 1 - self.senkou_b_period, i));
        }

        // Align Senkou B to same timeline as Senkou A
        let sb_offset = n - senkou_b.len();
        // Both should end at the same point (n-1)
        let sb_aligned: Vec<f64> = if senkou_b.len() >= aligned_len {
            senkou_b[senkou_b.len() - aligned_len..].to_vec()
        } else {
            let mut v = vec![senkou_b[0]; aligned_len - senkou_b.len()];
            v.extend_from_slice(&senkou_b);
            v
        };

        // Chikou Span = close displaced BACKWARDS
        // We approximate with the input close shifted
        // For this we need close data — but our input is (high, low) only
        // We'll use the midpoint of high/low as proxy
        let midpoint: Vec<f64> = (0..n).map(|i| (high[i] + low[i]) / 2.0).collect();
        let mut chikou = Vec::with_capacity(n);
        for i in 0..n {
            if i + self.displacement < n {
                chikou.push(midpoint[i + self.displacement]);
            } else {
                chikou.push(midpoint[n - 1]);
            }
        }

        // Cloud colors
        let min_len = senkou_a.len().min(sb_aligned.len());
        let mut cloud_green = Vec::with_capacity(min_len);
        let mut cloud_red = Vec::with_capacity(min_len);
        for i in 0..min_len {
            cloud_green.push(senkou_a[i] >= sb_aligned[i]);
            cloud_red.push(sb_aligned[i] > senkou_a[i]);
        }

        Ok(IchimokuOutput {
            tenkan_sen: aligned_tenkan,
            kijun_sen: aligned_kijun,
            senkou_span_a: senkou_a,
            senkou_span_b: sb_aligned,
            chikou_span: chikou,
            cloud_green,
            cloud_red,
        })
    }
}
