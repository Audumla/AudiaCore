use audiacore_errors::CodedError;
use audiacore_time::*;

#[test]
fn deadlines_are_evaluated_only_from_caller_supplied_time() {
    let deadline = Deadline::at(Timestamp::from_millis(100));

    assert!(!deadline.is_due(Timestamp::from_millis(99)));
    assert!(deadline.is_due(Timestamp::from_millis(100)));
    assert!(deadline.is_due(Timestamp::from_millis(101)));
}

#[test]
fn timer_set_orders_and_drains_due_timers_deterministically() {
    let mut timers = TimerSet::new();
    timers.arm(
        TimerId::new("later").unwrap(),
        Deadline::at(Timestamp::from_millis(20)),
    );
    timers.arm(
        TimerId::new("first-b").unwrap(),
        Deadline::at(Timestamp::from_millis(10)),
    );
    timers.arm(
        TimerId::new("first-a").unwrap(),
        Deadline::at(Timestamp::from_millis(10)),
    );

    assert_eq!(
        timers.next_deadline(),
        Some(Deadline::at(Timestamp::from_millis(10)))
    );
    assert_eq!(
        timers.drain_due(Timestamp::from_millis(10)),
        vec![
            TimerId::new("first-a").unwrap(),
            TimerId::new("first-b").unwrap(),
        ]
    );
    assert_eq!(
        timers.next_deadline(),
        Some(Deadline::at(Timestamp::from_millis(20)))
    );
    assert!(timers.drain_due(Timestamp::from_millis(19)).is_empty());
    assert_eq!(
        timers.drain_due(Timestamp::from_millis(20)),
        vec![TimerId::new("later").unwrap()]
    );
    assert_eq!(timers.next_deadline(), None);
}

#[test]
fn rearming_and_cancelling_return_the_replaced_deadline() {
    let id = TimerId::new("heartbeat").unwrap();
    let first = Deadline::at(Timestamp::from_millis(10));
    let second = Deadline::at(Timestamp::from_millis(20));
    let mut timers = TimerSet::new();

    assert_eq!(timers.arm(id.clone(), first), None);
    assert_eq!(timers.arm(id.clone(), second), Some(first));
    assert_eq!(timers.cancel(&id), Some(second));
    assert_eq!(timers.next_deadline(), None);
}

#[test]
fn timer_identifier_validation_has_stable_error_identity() {
    let error = TimerId::new(" ").unwrap_err();
    assert_eq!(error.code().as_str(), "VAL-TIME-001");
}

#[test]
fn default_and_new_are_empty_timer_sets() {
    assert_eq!(TimerSet::default(), TimerSet::new());
    assert_eq!(TimerSet::default().next_deadline(), None);
}
