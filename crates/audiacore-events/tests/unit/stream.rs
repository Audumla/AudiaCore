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
