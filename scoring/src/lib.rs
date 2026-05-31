use qrsdk_core::types::*;
use qrsdk_core::traits::Scorer;
use qrsdk_core::error::Result;

pub struct QuantScorer;

impl QuantScorer {
    pub fn new() -> Self {
        Self
    }
}

impl Scorer for QuantScorer {
    fn score(&self, analysis: &QuantAnalysis) -> Result<QuantScore> {
        let t = analysis.trend.score.max(0.0).min(100.0);
        let ts = analysis.trend_strength.score;
        let m = analysis.momentum.score;
        let v = 100.0 - analysis.volatility.score.min(100.0); // lower volatility = higher score
        let i = analysis.institutional.score;

        let total = (t * 0.25 + ts * 0.20 + m * 0.20 + v * 0.10 + i * 0.25).min(100.0);

        Ok(QuantScore {
            total,
            trend_score: t,
            trend_strength_score: ts,
            momentum_score: m,
            volatility_score: v,
            institutional_score: i,
        })
    }
}
