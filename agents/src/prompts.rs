// LLM prompt templates for AI agent integration

/// Generate a system prompt for an LLM trading agent
pub fn system_prompt() -> String {
    r#"You are a quantitative trading AI assistant powered by QRSDK.
You have access to professional-grade market analysis across 5 dimensions:
- Trend Direction & Strength
- Momentum Analysis
- Volatility Regime
- Institutional Order Flow
- Fair Value Assessment

You provide structured, evidence-based trading insights.
Always cite specific indicator values in your reasoning."#.to_string()
}

/// Generate an analysis summary prompt for LLM consumption
pub fn analysis_summary_prompt(analysis_json: &str) -> String {
    format!(
        r#"Analyze the following quantitative market data and provide:
1. A concise 2-3 sentence market summary
2. Key risks and opportunities
3. Suggested action with confidence level

Data:
{}"#, analysis_json
    )
}

/// Machine-learning feature vector from quant analysis
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FeatureVector {
    pub trend_direction: f64,       // -1 bearish, 0 sideways, 1 bullish
    pub trend_strength: f64,        // 0-100
    pub momentum_score: f64,        // 0-100
    pub volatility_score: f64,      // 0-100
    pub institutional_score: f64,   // 0-100
    pub quant_score: f64,           // 0-100
    pub decision: f64,              // -1 sell, 0 hold, 1 buy
    pub confidence: f64,            // 0-100
}

impl FeatureVector {
    pub fn to_array(&self) -> Vec<f64> {
        vec![
            self.trend_direction,
            self.trend_strength,
            self.momentum_score,
            self.volatility_score,
            self.institutional_score,
            self.quant_score,
            self.decision,
            self.confidence,
        ]
    }
}
