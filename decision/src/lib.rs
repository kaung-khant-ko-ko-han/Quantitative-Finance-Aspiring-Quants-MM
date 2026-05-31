use qrsdk_core::types::*;
use qrsdk_core::enums::*;
use qrsdk_core::error::Result;

pub struct DecisionEngine;

impl DecisionEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn decide(&self, analysis: &QuantAnalysis) -> Result<DecisionOutput> {
        let mut factors = Vec::new();
        let mut reasons = Vec::new();

        // Trend contribution
        let trend_impact = match analysis.trend.direction {
            TrendDirection::Bullish => analysis.trend.confidence * 0.3,
            TrendDirection::Bearish => -analysis.trend.confidence * 0.3,
            TrendDirection::Sideways => 0.0,
        };
        factors.push(Factor {
            name: "Trend".into(),
            impact: trend_impact,
            description: format!("{} with {:.0}% confidence", analysis.trend.direction.as_str(), analysis.trend.confidence),
        });

        // Momentum contribution
        let mom_impact = match analysis.momentum.state {
            MomentumState::Bullish => analysis.momentum.score * 0.25,
            MomentumState::Bearish => -analysis.momentum.score * 0.25,
            MomentumState::Neutral => 0.0,
        };
        factors.push(Factor {
            name: "Momentum".into(),
            impact: mom_impact,
            description: format!("{:?} with {:.0} score", analysis.momentum.state, analysis.momentum.score),
        });

        // Institutional bias
        let inst_impact = match analysis.institutional.bias {
            InstitutionalBias::Bullish => analysis.institutional.score * 0.25,
            InstitutionalBias::Bearish => -analysis.institutional.score * 0.25,
            InstitutionalBias::Neutral => 0.0,
        };
        factors.push(Factor {
            name: "Institutional".into(),
            impact: inst_impact,
            description: format!("{:?} with {:.0} score", analysis.institutional.bias, analysis.institutional.score),
        });

        let total_bias: f64 = factors.iter().map(|f| f.impact).sum();
        let confidence = total_bias.abs().min(100.0);

        let decision = if total_bias > 30.0 {
            reasons.push("Bullish signal across multiple engines".into());
            Decision::Buy
        } else if total_bias < -30.0 {
            reasons.push("Bearish signal across multiple engines".into());
            Decision::Sell
        } else {
            reasons.push("Mixed or insufficient signals".into());
            Decision::Hold
        };

        Ok(DecisionOutput {
            decision,
            confidence,
            quant_score: analysis.quant_score.clone(),
            reasons,
            contributing_factors: factors,
        })
    }
}
