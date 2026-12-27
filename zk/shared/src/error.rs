use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ZkError {
    #[error("invalid witness encoding")]
    InvalidEncoding,
    #[error("portfolio exceeds maximum size")]
    PortfolioTooLarge,
    #[error("empty portfolio")]
    EmptyPortfolio,
    #[error("positions or prices are not strictly sorted by asset id")]
    Unsorted,
    #[error("duplicate asset id")]
    DuplicateAsset,
    #[error("missing price for asset")]
    MissingPrice,
    #[error("commitment mismatch")]
    CommitmentMismatch,
    #[error("unsupported risk model version {0}")]
    UnsupportedModel(u32),
    #[error("unsupported decimals")]
    UnsupportedDecimals,
    #[error("invalid threshold")]
    InvalidThreshold,
    #[error("math error: {0}")]
    Math(&'static str),
    #[error("valid_until must be non-zero")]
    InvalidValidity,
}
