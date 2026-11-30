use crate::{CausationId, EventCursor, EventError, EventId, EventSequence, EventStreamId};
use audiacore_core::CorrelationId;
use std::{collections::VecDeque, num::NonZeroUsize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EventPolicy {
    retention_limit: Option<NonZeroUsize>,
}

impl EventPolicy {
    pub const fn unbounded() -> Self {
        Self {
            retention_limit: None,
        }
    }

    pub fn bounded(retention_limit: usize) -> Result<Self, EventError> {
        let retention_limit =
            NonZeroUsize::new(retention_limit).ok_or(EventError::ZeroRetentionLimit)?;
        Ok(Self {
            retention_limit: Some(retention_limit),
        })
    }

    pub fn retention_limit(self) -> Option<usize> {
        self.retention_limit.map(NonZeroUsize::get)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventEnvelope<E> {
    event_id: EventId,
    stream_id: EventStreamId,
    sequence: EventSequence,
    correlation_id: CorrelationId,
    causation_id: Option<CausationId>,
    payload: E,
}

impl<E> EventEnvelope<E> {
    pub fn event_id(&self) -> &EventId {
        &self.event_id
    }

    pub fn stream_id(&self) -> &EventStreamId {
        &self.stream_id
    }

    pub const fn sequence(&self) -> EventSequence {
        self.sequence
    }

    pub fn correlation_id(&self) -> &CorrelationId {
        &self.correlation_id
    }

    pub fn causation_id(&self) -> Option<&CausationId> {
        self.causation_id.as_ref()
    }

    pub fn payload(&self) -> &E {
        &self.payload
    }
}

#[derive(Debug)]
pub struct EventPage<'a, E> {
    events: Vec<&'a EventEnvelope<E>>,
    next_cursor: EventCursor,
    has_more: bool,
}

impl<'a, E> EventPage<'a, E> {
    pub fn events(&self) -> &[&'a EventEnvelope<E>] {
        &self.events
    }

    pub const fn next_cursor(&self) -> EventCursor {
        self.next_cursor
    }

    pub const fn has_more(&self) -> bool {
        self.has_more
    }
}

/// A mutable stream has a single writer. Copy individual envelopes for snapshots,
/// not the sequence allocator. Callers own uniqueness of stream and event IDs.
///
/// ```compile_fail
/// use audiacore_events::{EventStream, EventStreamId, EventPolicy};
/// let stream = EventStream::<()>::new(EventStreamId::new("stream").unwrap(), EventPolicy::unbounded());
/// let fork = stream.clone();
/// ```
#[derive(Debug)]
pub struct EventStream<E> {
    stream_id: EventStreamId,
    events: VecDeque<EventEnvelope<E>>,
    next_sequence: u64,
    policy: EventPolicy,
}

impl<E> EventStream<E> {
    pub fn new(stream_id: EventStreamId, policy: EventPolicy) -> Self {
        let events = policy
            .retention_limit()
            .map(VecDeque::with_capacity)
            .unwrap_or_default();
        Self {
            stream_id,
            events,
            next_sequence: 1,
            policy,
        }
    }

    pub fn stream_id(&self) -> &EventStreamId {
        &self.stream_id
    }

    pub const fn policy(&self) -> EventPolicy {
        self.policy
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn oldest_sequence(&self) -> Option<EventSequence> {
        self.events.front().map(EventEnvelope::sequence)
    }

    pub fn last_sequence(&self) -> Option<EventSequence> {
        self.events.back().map(EventEnvelope::sequence)
    }

    pub fn iter(&self) -> impl Iterator<Item = &EventEnvelope<E>> {
        self.events.iter()
    }

    pub fn append(
        &mut self,
        event_id: EventId,
        correlation_id: CorrelationId,
        causation_id: Option<CausationId>,
        payload: E,
    ) -> Result<EventSequence, EventError> {
        let sequence = EventSequence::new(self.next_sequence);
        let next_sequence = self
            .next_sequence
            .checked_add(1)
            .ok_or(EventError::SequenceExhausted)?;

        self.events.push_back(EventEnvelope {
            event_id,
            stream_id: self.stream_id.clone(),
            sequence,
            correlation_id,
            causation_id,
            payload,
        });
        self.next_sequence = next_sequence;

        if let Some(limit) = self.policy.retention_limit() {
            while self.events.len() > limit {
                self.events.pop_front();
            }
        }

        Ok(sequence)
    }

    pub fn page_after(
        &self,
        cursor: EventCursor,
        limit: usize,
    ) -> Result<EventPage<'_, E>, EventError> {
        if limit == 0 {
            return Err(EventError::ZeroPageLimit);
        }

        let Some(oldest) = self.oldest_sequence() else {
            if cursor.get() > 0 {
                return Err(EventError::CursorAhead {
                    cursor,
                    latest_available: EventSequence::new(0),
                });
            }
            return Ok(EventPage {
                events: Vec::new(),
                next_cursor: cursor,
                has_more: false,
            });
        };
        let latest = self.last_sequence().unwrap_or(oldest);

        if cursor.get().saturating_add(1) < oldest.get() {
            return Err(EventError::CursorExpired {
                cursor,
                oldest_available: oldest,
            });
        }
        if cursor.get() > latest.get() {
            return Err(EventError::CursorAhead {
                cursor,
                latest_available: latest,
            });
        }

        let events = self
            .events
            .iter()
            .filter(|event| event.sequence().get() > cursor.get())
            .take(limit)
            .collect::<Vec<_>>();
        let next_cursor = events
            .last()
            .map(|event| EventCursor::from_sequence(event.sequence()))
            .unwrap_or(cursor);
        let has_more = self
            .events
            .iter()
            .any(|event| event.sequence().get() > next_cursor.get());

        Ok(EventPage {
            events,
            next_cursor,
            has_more,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use audiacore_errors::CodedError;

    #[test]
    fn sequence_exhaustion_never_wraps_or_appends() {
        let mut events = EventStream::new(
            EventStreamId::new("job-42").unwrap(),
            EventPolicy::unbounded(),
        );
        events.next_sequence = u64::MAX;
        let error = events
            .append(
                EventId::new("last").unwrap(),
                CorrelationId::new("corr").unwrap(),
                None,
                (),
            )
            .unwrap_err();
        assert_eq!(error.code().as_str(), "RES-EVENT-001");
        assert!(events.is_empty());
        assert_eq!(events.next_sequence, u64::MAX);
    }
}
