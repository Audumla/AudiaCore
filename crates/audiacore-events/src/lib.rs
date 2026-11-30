//! Caller-owned ordered domain-event streams with explicit retention policy.
//!
//! This capability owns event identity, correlation/causation metadata,
//! monotonic sequence assignment, bounded in-memory retention, and cursor
//! paging. It is not a bus, broker, publisher, subscription registry, durable
//! store, retry engine, or transport.

mod error;
mod identity;
mod stream;

pub use error::{EventError, EventIdError};
pub use identity::{CausationId, EventCursor, EventId, EventSequence, EventStreamId};
pub use stream::{EventEnvelope, EventPage, EventPolicy, EventStream};
