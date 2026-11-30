use audiacore_errors::{CodedError, ErrorCode};

const EMPTY_SLOT: ErrorCode = ErrorCode::new("VAL-TEMPLATE-001");
const UNCLOSED_SLOT: ErrorCode = ErrorCode::new("VAL-TEMPLATE-002");
const INVALID_PLACEHOLDER: ErrorCode = ErrorCode::new("VAL-TEMPLATE-003");
const MISSING_VALUE: ErrorCode = ErrorCode::new("RES-TEMPLATE-001");

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateError {
    #[error("template path must not be empty")]
    EmptySlot,
    #[error("template placeholder is not closed")]
    UnclosedSlot,
    #[error("invalid template placeholder syntax")]
    InvalidPlaceholder,
    #[error("missing template value: {0}")]
    MissingValue(String),
}

impl CodedError for TemplateError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::EmptySlot => EMPTY_SLOT,
            Self::UnclosedSlot => UNCLOSED_SLOT,
            Self::InvalidPlaceholder => INVALID_PLACEHOLDER,
            Self::MissingValue(_) => MISSING_VALUE,
        }
    }
}
