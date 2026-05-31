use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Indicator error: {0}")]
    Indicator(String),

    #[error("Engine error: {0}")]
    Engine(String),

    #[error("Matrix error: {0}")]
    Matrix(String),

    #[error("Config error: {0}")]
    Config(String),

    #[error("Data error: {0}")]
    Data(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Not implemented: {0}")]
    NotImplemented(String),
}
