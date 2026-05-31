// JSON Schemas for AI/ML integration

pub const QUANT_ANALYSIS_SCHEMA: &str = r#"{
    "type": "object",
    "properties": {
        "trend": {
            "type": "object",
            "properties": {
                "direction": {"type": "string", "enum": ["Bullish", "Bearish", "Sideways"]},
                "confidence": {"type": "number"},
                "score": {"type": "number"},
                "reasons": {"type": "array", "items": {"type": "string"}}
            }
        },
        "quant_score": {
            "type": "object",
            "properties": {
                "total": {"type": "number"},
                "trend_score": {"type": "number"},
                "trend_strength_score": {"type": "number"},
                "momentum_score": {"type": "number"},
                "volatility_score": {"type": "number"},
                "institutional_score": {"type": "number"}
            }
        },
        "decision": {
            "type": "object",
            "properties": {
                "decision": {"type": "string", "enum": ["Buy", "Sell", "Hold"]},
                "confidence": {"type": "number"},
                "reasons": {"type": "array", "items": {"type": "string"}}
            }
        }
    }
}"#;
