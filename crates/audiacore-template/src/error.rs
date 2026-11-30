use audiacore_errors::{CodedError, ErrorCode};
use std::{error::Error, fmt};

const EMPTY_SLOT: ErrorCode = ErrorCode::new("VAL-TEMPLATE-001");
const UNCLOSED_SLOT: ErrorCode = ErrorCode::new("VAL-TEMPLATE-002");
const MISSING_VALUE: ErrorCode = ErrorCode::new("RES-TEMPLATE-001");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateError {
    EmptySlot,
    UnclosedSlot,
    MissingValue(String),
}

impl CodedError for TemplateError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::EmptySlot => EMPTY_SLOT,
            Self::UnclosedSlot => UNCLOSED_SLOT,
            Self::MissingValue(_) => MISSING_VALUE,
        }
    }
}

impl fmt::Display for TemplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySlot => f.write_str("template path must not be empty"),
            Self::UnclosedSlot => f.write_str("template placeholder is not closed"),
            Self::MissingValue(path) => write!(f, "missing template value: {path}"),
        }
    }
}

impl Error for TemplateError {}
