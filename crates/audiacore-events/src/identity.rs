use audiacore_errors::{CodedError, ErrorCode};
use std::{error::Error, fmt};

const EVENT_ID_EMPTY: ErrorCode = ErrorCode::new("VAL-EVENT-001");

macro_rules! event_id {
    ($name:ident, $label:literal) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, EventIdError> {
                let value = value.into();
                if value.trim().is_empty() {
                    return Err(EventIdError($label));
                }
                Ok(Self(value))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

event_id!(EventId, "event id");
event_id!(EventStreamId, "event stream id");
event_id!(CausationId, "causation id");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventIdError(&'static str);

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventSequence(u64);

impl EventSequence {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventCursor(u64);

impl EventCursor {
    pub const fn start() -> Self {
        Self(0)
    }

    pub const fn new(last_seen_sequence: u64) -> Self {
        Self(last_seen_sequence)
    }

    pub const fn from_sequence(sequence: EventSequence) -> Self {
        Self(sequence.get())
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}
