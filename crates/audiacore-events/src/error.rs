use crate::{EventCursor, EventSequence};
use audiacore_errors::{CodedError, ErrorCode};

const EVENT_ID_EMPTY: ErrorCode = ErrorCode::new("VAL-EVENT-001");

const ZERO_RETENTION_LIMIT: ErrorCode = ErrorCode::new("VAL-EVENT-002");
const ZERO_PAGE_LIMIT: ErrorCode = ErrorCode::new("VAL-EVENT-003");
const CURSOR_EXPIRED: ErrorCode = ErrorCode::new("CON-EVENT-001");
const CURSOR_AHEAD: ErrorCode = ErrorCode::new("CON-EVENT-002");
const SEQUENCE_EXHAUSTED: ErrorCode = ErrorCode::new("RES-EVENT-001");

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EventError {
    #[error("event retention limit must be greater than zero")]
    ZeroRetentionLimit,
    #[error("event page limit must be greater than zero")]
    ZeroPageLimit,
    #[error("event cursor {} expired; oldest available sequence is {}", .cursor.get(), .oldest_available.get())]
    CursorExpired {
        cursor: EventCursor,
        oldest_available: EventSequence,
    },
    #[error("event cursor {} is ahead of latest available sequence {}", .cursor.get(), .latest_available.get())]
    CursorAhead {
        cursor: EventCursor,
        latest_available: EventSequence,
    },
    #[error("event sequence space is exhausted")]
    SequenceExhausted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{0} must not be empty")]
pub struct EventIdError(pub(super) &'static str);

impl CodedError for EventIdError {
    fn code(&self) -> ErrorCode {
        EVENT_ID_EMPTY
    }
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
