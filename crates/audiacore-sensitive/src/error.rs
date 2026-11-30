use audiacore_errors::{CodedError, ErrorCode};
use std::{error::Error, fmt};

const EMPTY_KEY: ErrorCode = ErrorCode::new("VAL-SENSITIVE-001");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensitiveError {
    EmptyKey,
}

impl CodedError for SensitiveError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::EmptyKey => EMPTY_KEY,
        }
    }
}

impl fmt::Display for SensitiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKey => f.write_str("sensitive key must not be empty"),
        }
    }
}

impl Error for SensitiveError {}
