use crate::{EventCursor, EventSequence};
use audiacore_errors::{CodedError, ErrorCode};
use std::{error::Error, fmt};

const EVENT_ID_EMPTY: ErrorCode = ErrorCode::new("VAL-EVENT-001");

const ZERO_RETENTION_LIMIT: ErrorCode = ErrorCode::new("VAL-EVENT-002");
const ZERO_PAGE_LIMIT: ErrorCode = ErrorCode::new("VAL-EVENT-003");
const CURSOR_EXPIRED: ErrorCode = ErrorCode::new("CON-EVENT-001");
const CURSOR_AHEAD: ErrorCode = ErrorCode::new("CON-EVENT-002");
const SEQUENCE_EXHAUSTED: ErrorCode = ErrorCode::new("RES-EVENT-001");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventError {
    ZeroRetentionLimit,
    ZeroPageLimit,
    CursorExpired {
        cursor: EventCursor,
        oldest_available: EventSequence,
    },
    CursorAhead {
        cursor: EventCursor,
        latest_available: EventSequence,
    },
    SequenceExhausted,
}

impl CodedError for EventError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::ZeroRetentionLimit => ZERO_RETENTION_LIMIT,
            Self::ZeroPageLimit => ZERO_PAGE_LIMIT,
            Self::CursorExpired { .. } => CURSOR_EXPIRED,
            Self::CursorAhead { .. } => CURSOR_AHEAD,
            Self::SequenceExhausted => SEQUENCE_EXHAUSTED,
        }
    }
}

impl fmt::Display for EventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroRetentionLimit => {
                f.write_str("event retention limit must be greater than zero")
            }
            Self::ZeroPageLimit => f.write_str("event page limit must be greater than zero"),
            Self::CursorExpired {
                cursor,
                oldest_available,
            } => write!(
                f,
                "event cursor {} expired; oldest available sequence is {}",
                cursor.get(),
                oldest_available.get()
            ),
            Self::CursorAhead {
                cursor,
                latest_available,
            } => write!(
                f,
                "event cursor {} is ahead of latest available sequence {}",
                cursor.get(),
                latest_available.get()
            ),
            Self::SequenceExhausted => f.write_str("event sequence space is exhausted"),
        }
    }
}

impl Error for EventError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventIdError(pub(super) &'static str);

impl CodedError for EventIdError {
    fn code(&self) -> ErrorCode {
        EVENT_ID_EMPTY
    }
}

impl fmt::Display for EventIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} must not be empty", self.0)
    }
}

impl Error for EventIdError {}
