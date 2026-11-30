use audiacore_errors::CodedError;
use audiacore_host::{FileHost, FileWriteAuthority};
use audiacore_managed_content::*;
use audiacore_reconcile::ReconcileAction;
use std::error::Error;

mod common;
use common::*;

#[test]
fn create_replace_delete_flow_is_explicit() {
    let host = MemoryFileHost::default();
    let target = target();

    let observed = observe(&host, &read_authority(), &target).unwrap();
    let create = plan(&target, &observed, &Some(b"one".to_vec()));
    assert_eq!(create.target(), &target);
    assert_eq!(
        apply(&host, &read_authority(), &write_authority(), &create).unwrap(),
        ManagedContentApplyResult::Created
    );

    let observed = observe(&host, &read_authority(), &target).unwrap();
    let replace = plan(&target, &observed, &Some(b"two".to_vec()));
    assert_eq!(
        apply(&host, &read_authority(), &write_authority(), &replace).unwrap(),
        ManagedContentApplyResult::Replaced
    );

    let observed = observe(&host, &read_authority(), &target).unwrap();
    let delete = plan(&target, &observed, &None);
    assert_eq!(
        apply(&host, &read_authority(), &write_authority(), &delete).unwrap(),
        ManagedContentApplyResult::Deleted
    );
    assert_eq!(observe(&host, &read_authority(), &target).unwrap(), None);
}

#[test]
fn unchanged_desired_bytes_produce_noop_without_host_mutation() {
    let host = MemoryFileHost::default();
    let target = target();
    host.write(&write_authority(), target.path(), b"same")
        .unwrap();

    let observed = observe(&host, &read_authority(), &target).unwrap();
    let planned = plan(&target, &observed, &Some(b"same".to_vec()));
    assert_eq!(planned.action(), &ReconcileAction::Noop);
    let before = host.mutation_counts();
    assert_eq!(
        apply(&host, &read_authority(), &write_authority(), &planned).unwrap(),
        ManagedContentApplyResult::Noop
    );
    assert_eq!(
        observe(&host, &read_authority(), &target).unwrap(),
        observed
    );
    assert_eq!(host.mutation_counts(), before);
}

#[test]
fn stale_create_replace_delete_and_noop_never_mutate() {
    let host = MemoryFileHost::default();
    let target = target();
    for (expected, desired) in [
        (None, Some(b"new".to_vec())),
        (Some(b"old".to_vec()), Some(b"new".to_vec())),
        (Some(b"old".to_vec()), None),
        (Some(b"old".to_vec()), Some(b"old".to_vec())),
    ] {
        let planned = plan(&target, &expected, &desired);
        host.write(&write_authority(), target.path(), b"other")
            .unwrap();
        let before = host.mutation_counts();
        let error = apply(&host, &read_authority(), &write_authority(), &planned).unwrap_err();
        assert_eq!(host.mutation_counts(), before);
        assert_eq!(error.code().as_str(), "CON-MCONTENT-001");
        assert_eq!(
            observe(&host, &read_authority(), &target).unwrap(),
            Some(b"other".to_vec())
        );
    }
}

#[test]
fn mismatched_authority_roots_are_rejected() {
    let host = MemoryFileHost::default();
    let planned = plan(&target(), &None, &Some(b"new".to_vec()));
    let writer = FileWriteAuthority::new(authority_root().join("other")).unwrap();
    let error = apply(&host, &read_authority(), &writer, &planned).unwrap_err();
    assert_eq!(error.code().as_str(), "CON-MCONTENT-002");
}

#[test]
fn plan_carries_the_exact_target_used_for_application() {
    let target = ManagedContentTarget::new("one.conf");
    let planned = plan(&target, &None, &Some(b"value".to_vec()));

    assert_eq!(planned.target(), &target);
    assert!(!format!("{planned:?}").contains(&format!("{:?}", b"value".to_vec())));
    let replacement = plan(
        &target,
        &Some(b"private-old".to_vec()),
        &Some(b"private-new".to_vec()),
    );
    for bytes in [b"private-old", b"private-new"] {
        assert!(!format!("{replacement:?}").contains(&format!("{:?}", bytes.to_vec())));
    }
    assert_eq!(
        planned.action(),
        &ReconcileAction::Create(b"value".to_vec())
    );
}

#[test]
fn observe_and_apply_host_failures_share_stable_boundary_identity() {
    let target = target();
    let observe_error = observe(
        &FailingFileHost { fail_read: true },
        &read_authority(),
        &target,
    )
    .unwrap_err();
    assert_eq!(observe_error.code().as_str(), "IO-MCONTENT-001");
    assert_eq!(
        observe_error.source().unwrap().to_string(),
        "observe failed"
    );

    let planned = plan(&target, &None, &Some(b"value".to_vec()));
    let apply_error = apply(
        &FailingFileHost { fail_read: false },
        &read_authority(),
        &write_authority(),
        &planned,
    )
    .unwrap_err();
    assert_eq!(apply_error.code().as_str(), "IO-MCONTENT-001");
    assert_eq!(apply_error.source().unwrap().to_string(), "write failed");
}
