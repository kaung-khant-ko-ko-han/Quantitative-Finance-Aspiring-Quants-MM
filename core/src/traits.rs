use crate::types::*;
use crate::error::Result;

/// Every indicator must implement this trait
pub trait Indicator {
    type Input;
    type Output;

    fn name(&self) -> &'static str;
    fn calculate(&self, input: &Self::Input) -> Result<Self::Output>;
}

/// Every analysis engine must implement this trait
pub trait Engine {
    type Input;
    type Output;

    fn name(&self) -> &'static str;
    fn analyze(&self, input: &Self::Input) -> Result<Self::Output>;
}

/// Matrix rule: a single cause-effect condition
pub trait MatrixRule: Send + Sync {
    fn evaluate(&self, data: &serde_json::Value) -> Option<(String, f64)>;
    fn description(&self) -> &str;
}

/// Configurable matrix engine
pub trait MatrixEngine: Send + Sync {
    type Output;
    fn evaluate(&self, data: &serde_json::Value) -> Result<(Self::Output, Vec<(String, f64)>)>;
    fn load_rules(&mut self, path: &str) -> Result<()>;
}

/// Quant scoring engine
pub trait Scorer: Send + Sync {
    fn score(&self, analyses: &QuantAnalysis) -> Result<QuantScore>;
}
