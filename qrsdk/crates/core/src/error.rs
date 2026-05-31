//! Error types for the QRSDK framework.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum QrsdkError {
    #[error("Insufficient data: need {need} bars, have {have}")]
    InsufficientData { need: usize, have: usize },

    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),

    #[error("Market data error: {0}")]
    MarketData(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Indicator error: {0}")]
    Indicator(String),

    #[error("Engine error: {0}")]
    Engine(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Unknown pair: {0}")]
    UnknownPair(String),
}

pub type Result<T> = std::result::Result<T, QrsdkError>;
