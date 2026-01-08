use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LogGeneratorError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    #[error("Invalid timestamp format: {0}")]
    InvalidTimestamp(String),

    #[error("Generation failed: {0}")]
    GenerationFailed(String),
}

#[derive(Error, Debug)]
pub enum IpPoolError {
    #[error("IP pool should never be empty")]
    Empty,
}

#[derive(Error, Debug)]
pub enum IpRangeError {
    #[error("IP address empty")]
    Empty,

    #[error("Invalid IP address with mask format")]
    IpWithMaskError,

    #[error("Invalid prefix length")]
    PrefixLengthError,

    #[error("Invalid IP address format: {0}")]
    IpParseError(#[from] std::net::AddrParseError),

    #[error("Invlid Mask: {0}")]
    MaskParseError(#[from] std::num::ParseIntError),
}

#[derive(Error, Debug)]
pub enum RandLogError {
    #[error(transparent)]
    IpRange(#[from] IpRangeError),

    #[error(transparent)]
    IpPool(#[from] IpPoolError),

    #[error(transparent)]
    LogGenerator(#[from] LogGeneratorError),
}
