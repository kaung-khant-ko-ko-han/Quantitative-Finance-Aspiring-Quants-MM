use qrsdk_core::traits::Indicator;
use qrsdk_core::error::{Result, Error};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PremiumDiscountOutput {
    pub premium: Vec<bool>,
    pub discount: Vec<bool>,
    pub ratio: Vec<f64>,
}

pub struct PremiumDiscount;

impl PremiumDiscount {
    pub fn new() -> Self { Self }
}

impl Indicator for PremiumDiscount {
    type Input = (Vec<f64>, Vec<f64>); // (close, vwap)
    type Output = PremiumDiscountOutput;

    fn name(&self) -> &'static str { "Premium/Discount" }

    fn calculate(&self, input: &Self::Input) -> Result<Self::Output> {
        let (close, vwap) = input;
        let n = close.len().min(vwap.len());
        if n == 0 { return Err(Error::Data("Empty data".into())); }

        let mut premium = Vec::with_capacity(n);
        let mut discount = Vec::with_capacity(n);
        let mut ratio = Vec::with_capacity(n);

        for i in 0..n {
            let r = if vwap[i] != 0.0 {
                (close[i] - vwap[i]) / vwap[i] * 100.0
            } else { 0.0 };
            premium.push(r > 0.0);
            discount.push(r < 0.0);
            ratio.push(r);
        }

        Ok(PremiumDiscountOutput { premium, discount, ratio })
    }
}
