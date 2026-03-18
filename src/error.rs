use thiserror::Error;

#[derive(Error, Debug)]
pub enum JepisError {
    #[error("Invalid Operation: {0}")]
    InvalidOperation(String),

    #[error("Invalid key: Value for key-{0} does not exist")]
    InvalidKey(String),
}