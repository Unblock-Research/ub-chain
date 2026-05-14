use thiserror::Error;

#[derive(Error, Debug)]
pub enum UbError {
    #[error("Storage error: {0}")]
    Storage(String),
    #[error("Consensus error: {0}")]
    Consensus(String),
    #[error("Network error: {0}")]
    Network(String),
    #[error("Execution error: {0}")]
    Execution(String),
    #[error("RPC error: {0}")]
    Rpc(String),
    #[error("Serialization error: {0}")]
    Serialization(String),
    #[error("Invalid signature")]
    InvalidSignature,
    #[error("Invalid block: {0}")]
    InvalidBlock(String),
    #[error("{0}")]
    Other(String),
}
