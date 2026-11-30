//! Deterministic caller-owned deadline and timer semantics.
//!
//! Callers supply absolute timestamps explicitly. This crate does not read a
//! clock, sleep, schedule work, spawn tasks, or register global timers.

use std::{collections::BTreeMap, error::Error, fmt};

use audiacore_errors::{CodedError, ErrorCode};

const TIMER_ID_EMPTY: ErrorCode = ErrorCode::new("VAL-TIME-001");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(u64);

impl Timestamp {
    pub const fn from_millis(value: u64) -> Self {
        Self(value)
    }

    pub const fn as_millis(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Deadline(Timestamp);

impl Deadline {
    pub const fn at(timestamp: Timestamp) -> Self {
        Self(timestamp)
    }

    pub const fn timestamp(self) -> Timestamp {
        self.0
    }

    pub const fn is_due(self, now: Timestamp) -> bool {
        now.0 >= self.0.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimerId(String);

impl TimerId {
    pub fn new(value: impl Into<String>) -> Result<Self, TimerIdError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(TimerIdError);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerSet {
    timers: BTreeMap<TimerId, Deadline>,
}

#[allow(clippy::new_without_default)]
impl TimerSet {
    pub fn new() -> Self {
        Self {
            timers: BTreeMap::new(),
        }
    }

    pub fn arm(&mut self, id: TimerId, deadline: Deadline) -> Option<Deadline> {
        self.timers.insert(id, deadline)
    }

    pub fn cancel(&mut self, id: &TimerId) -> Option<Deadline> {
        self.timers.remove(id)
    }

    pub fn next_deadline(&self) -> Option<Deadline> {
        self.timers.values().copied().min()
    }

    pub fn drain_due(&mut self, now: Timestamp) -> Vec<TimerId> {
        let mut due = self
            .timers
            .iter()
            .filter(|(_, deadline)| deadline.is_due(now))
            .map(|(id, deadline)| (deadline.timestamp(), id.clone()))
            .collect::<Vec<_>>();
        due.sort();

        for (_, id) in &due {
            self.timers.remove(id);
        }

        due.into_iter().map(|(_, id)| id).collect()
    }
}
