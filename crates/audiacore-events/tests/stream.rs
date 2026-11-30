use audiacore_core::CorrelationId;
use audiacore_errors::CodedError;
use audiacore_events::*;

#[derive(Debug, Clone, PartialEq, Eq)]
enum JobEvent {
    Started,
    Progress(u8),
    Completed,
}

fn stream(policy: EventPolicy) -> EventStream<JobEvent> {
    EventStream::new(EventStreamId::new("job-42").unwrap(), policy)
}

fn append(stream: &mut EventStream<JobEvent>, id: u64, payload: JobEvent) {
    stream
        .append(
            EventId::new(format!("event-{id}")).unwrap(),
            CorrelationId::new("corr-42").unwrap(),
            None,
            payload,
        )
        .unwrap();
}

#[test]
fn policy_is_explicit_and_stream_assigns_monotonic_order() {
    let policy = EventPolicy::unbounded();
    let mut events = stream(policy);
    append(&mut events, 1, JobEvent::Started);
    append(&mut events, 2, JobEvent::Completed);

    assert_eq!(events.policy(), policy);
    assert_eq!(events.len(), 2);
    assert_eq!(events.last_sequence(), Some(EventSequence::new(2)));
    assert_eq!(
        events.iter().nth(1).unwrap().payload(),
        &JobEvent::Completed
    );
}

#[test]
fn bounded_retention_expires_old_cursor_and_pages_retained_evidence() {
    let mut events = stream(EventPolicy::bounded(3).unwrap());
    append(&mut events, 1, JobEvent::Started);
    append(&mut events, 2, JobEvent::Progress(1));
    append(&mut events, 3, JobEvent::Progress(2));
    append(&mut events, 4, JobEvent::Completed);

    assert_eq!(events.oldest_sequence(), Some(EventSequence::new(2)));
    let expired = events.page_after(EventCursor::start(), 2).unwrap_err();
    assert_eq!(expired.code().as_str(), "CON-EVENT-001");

    let first = events.page_after(EventCursor::new(1), 2).unwrap();
    assert_eq!(first.events().len(), 2);
    assert_eq!(first.next_cursor(), EventCursor::new(3));
    assert!(first.has_more());

    let second = events.page_after(first.next_cursor(), 2).unwrap();
    assert_eq!(second.events().len(), 1);
    assert_eq!(second.next_cursor(), EventCursor::new(4));
    assert!(!second.has_more());
}

#[test]
fn ahead_empty_and_zero_limit_have_distinct_semantics() {
    let events = stream(EventPolicy::unbounded());
    assert!(
        events
            .page_after(EventCursor::start(), 1)
            .unwrap()
            .events()
            .is_empty()
    );

    let ahead = events.page_after(EventCursor::new(1), 1).unwrap_err();
    assert_eq!(ahead.code().as_str(), "CON-EVENT-002");

    let zero = events.page_after(EventCursor::start(), 0).unwrap_err();
    assert_eq!(zero.code().as_str(), "VAL-EVENT-003");
}

#[test]
fn invalid_policy_and_identifier_have_stable_codes() {
    assert_eq!(
        EventPolicy::bounded(0).unwrap_err().code().as_str(),
        "VAL-EVENT-002"
    );
    assert_eq!(
        EventId::new(" ").unwrap_err().code().as_str(),
        "VAL-EVENT-001"
    );
}

#[test]
fn large_retention_is_a_limit_not_an_upfront_allocation() {
    let mut events = EventStream::new(
        EventStreamId::new("large").unwrap(),
        EventPolicy::bounded(usize::MAX).unwrap(),
    );
    assert!(events.is_empty());
    events
        .append(
            EventId::new("first").unwrap(),
            CorrelationId::new("corr").unwrap(),
            None,
            (),
        )
        .unwrap();
    assert_eq!(events.len(), 1);
}

#[test]
fn pages_use_retained_offsets_after_ring_wraparound() {
    let mut events = stream(EventPolicy::bounded(3).unwrap());
    for id in 1..=12 {
        append(&mut events, id, JobEvent::Progress(id as u8));
    }
    for cursor in 9..=12 {
        for limit in [1, 2, 3, usize::MAX] {
            let page = events.page_after(EventCursor::new(cursor), limit).unwrap();
            let expected = ((cursor + 1)..=12).take(limit).collect::<Vec<_>>();
            assert_eq!(
                page.events()
                    .iter()
                    .map(|event| event.sequence().get())
                    .collect::<Vec<_>>(),
                expected
            );
            let last = expected.last().copied().unwrap_or(cursor);
            assert_eq!(page.next_cursor(), EventCursor::new(last));
            assert_eq!(page.has_more(), last < 12);
        }
    }
}
