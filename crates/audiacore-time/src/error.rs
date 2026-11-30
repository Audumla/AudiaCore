use audiacore_errors::{CodedError, ErrorCode};
use std::{error::Error, fmt};

const TIMER_ID_EMPTY: ErrorCode = ErrorCode::new("VAL-TIME-001");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerIdError;

impl CodedError for TimerIdError {
    fn code(&self) -> ErrorCode {
        TIMER_ID_EMPTY
    }
}

impl fmt::Display for TimerIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("timer identifier must not be empty")
    }
}

impl Error for TimerIdError {}
