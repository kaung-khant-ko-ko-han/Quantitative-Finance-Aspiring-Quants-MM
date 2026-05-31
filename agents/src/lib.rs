// QRSDK AI Agent Integration
// Structured JSON interfaces for LLM, ML, and RL integration
//
// All analysis output is already JSON-serializable via serde.
// This module provides agent-ready wrappers, prompt templates,
// and structured interaction formats.

pub mod prompts;
pub mod schemas;

/// Agent context: what the agent knows about the current market
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentContext {
    pub symbol: String,
    pub timestamp: i64,
    pub market_state: String,
    pub quant_score: f64,
    pub decision: String,
    pub confidence: f64,
}

/// Agent action: what the agent can do
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum AgentAction {
    Analyze(String),
    Scan(String),
    Explain(String),
    Alert(String, f64),
}

/// Agent response format
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentResponse {
    pub action: AgentAction,
    pub summary: String,
    pub confidence: f64,
    pub data: serde_json::Value,
    pub timestamp: i64,
}
