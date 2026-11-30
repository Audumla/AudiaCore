use audiacore_core::*;

#[test]
fn identifiers_reject_empty_values() {
    for value in ["", " ", "\t\n"] {
        assert!(ApplicationId::new(value).is_err());
        assert!(ExecutionId::new(value).is_err());
        assert!(CorrelationId::new(value).is_err());
    }
}

#[test]
fn identifiers_preserve_non_empty_values() {
    let id = ApplicationId::new("app-one").unwrap();
    assert_eq!(id.as_str(), "app-one");
    assert_eq!(id.to_string(), "app-one");
}

#[test]
fn execution_context_carries_identity_without_runtime_semantics() {
    let execution = ExecutionContext::new(
        ExecutionId::new("exec-1").unwrap(),
        CorrelationId::new("corr-1").unwrap(),
    );

    assert_eq!(execution.execution_id().as_str(), "exec-1");
    assert_eq!(execution.correlation_id().as_str(), "corr-1");
}

#[test]
fn application_composition_is_opaque_mutable_and_replaceable() {
    let mut application = Application::new(ApplicationId::new("demo").unwrap(), ("events", 4_u32));

    application.composition_mut().1 = 8;
    let mapped = application.map(|(_, retention)| retention as u64);

    assert_eq!(mapped.id().as_str(), "demo");
    assert_eq!(*mapped.composition(), 8_u64);
    assert_eq!(mapped.into_composition(), 8_u64);
}
