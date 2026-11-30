use audiacore_errors::CodedError;
use audiacore_host::{FileHost, FileReadAuthority, FileWriteAuthority};
use audiacore_managed_content::*;
use audiacore_reconcile::ReconcileAction;
use std::{error::Error, path::Path};

mod common;
use common::*;

#[test]
fn create_replace_delete_flow_is_explicit() {
    let host = MemoryFileHost::default();
    let target = target();

    let observed = observe(&host, &read_authority(), &target).unwrap();
    let create = plan(observed, &Some(b"one".to_vec()));
    assert_eq!(create.target(), &target);
    assert_eq!(
        apply(&host, &read_authority(), &write_authority(), &create).unwrap(),
        ManagedContentApplyResult::Created
    );

    let observed = observe(&host, &read_authority(), &target).unwrap();
    let replace = plan(observed, &Some(b"two".to_vec()));
    assert_eq!(
        apply(&host, &read_authority(), &write_authority(), &replace).unwrap(),
        ManagedContentApplyResult::Replaced
    );

    let observed = observe(&host, &read_authority(), &target).unwrap();
    let delete = plan(observed, &None);
    assert_eq!(
        apply(&host, &read_authority(), &write_authority(), &delete).unwrap(),
        ManagedContentApplyResult::Deleted
    );
    assert_eq!(
        observe(&host, &read_authority(), &target)
            .unwrap()
            .contents(),
        None
    );
}

#[test]
fn unchanged_desired_bytes_produce_noop_without_host_mutation() {
    let host = MemoryFileHost::default();
    let target = target();
    host.write(&write_authority(), &target, b"same").unwrap();

    let observed = observe(&host, &read_authority(), &target).unwrap();
    let planned = plan(observed, &Some(b"same".to_vec()));
    assert_eq!(planned.action(), &ReconcileAction::Noop);
    let before = host.mutation_counts();
    assert_eq!(
        apply(&host, &read_authority(), &write_authority(), &planned).unwrap(),
        ManagedContentApplyResult::Noop
    );
    assert_eq!(
        observe(&host, &read_authority(), &target)
            .unwrap()
            .contents(),
        Some(b"same".as_slice())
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
        match expected {
            Some(bytes) => host.write(&write_authority(), &target, &bytes).unwrap(),
            None => host.remove(&write_authority(), &target).unwrap(),
        }
        let observed = observe(&host, &read_authority(), &target).unwrap();
        let planned = plan(observed, &desired);
        host.write(&write_authority(), &target, b"other").unwrap();
        let before = host.mutation_counts();
        let error = apply(&host, &read_authority(), &write_authority(), &planned).unwrap_err();
        assert_eq!(host.mutation_counts(), before);
        assert_eq!(error.code().as_str(), "CON-MCONTENT-001");
        assert_eq!(
            observe(&host, &read_authority(), &target)
                .unwrap()
                .contents(),
            Some(b"other".as_slice())
        );
    }
}

#[test]
fn mismatched_authority_roots_are_rejected() {
    let host = MemoryFileHost::default();
    let observed = observe(&host, &read_authority(), &target()).unwrap();
    let planned = plan(observed, &Some(b"new".to_vec()));
    let writer = FileWriteAuthority::new(authority_root().join("other")).unwrap();
    let error = apply(&host, &read_authority(), &writer, &planned).unwrap_err();
    assert_eq!(error.code().as_str(), "CON-MCONTENT-002");
}

#[test]
fn plan_carries_the_exact_target_used_for_application() {
    let host = MemoryFileHost::default();
    let target = Path::new("one.conf");
    let observed = observe(&host, &read_authority(), target).unwrap();
    let planned = plan(observed, &Some(b"value".to_vec()));

    assert_eq!(planned.target(), target);
    assert!(!format!("{planned:?}").contains(&format!("{:?}", b"value".to_vec())));
    host.write(&write_authority(), target, b"private-old")
        .unwrap();
    let observed = observe(&host, &read_authority(), target).unwrap();
    assert!(!format!("{observed:?}").contains(&format!("{:?}", b"private-old".to_vec())));
    let replacement = plan(observed, &Some(b"private-new".to_vec()));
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

    let host = FailingFileHost { fail_read: false };
    let observed = observe(&host, &read_authority(), &target).unwrap();
    let planned = plan(observed, &Some(b"value".to_vec()));
    let apply_error = apply(&host, &read_authority(), &write_authority(), &planned).unwrap_err();
    assert_eq!(apply_error.code().as_str(), "IO-MCONTENT-001");
    assert_eq!(apply_error.source().unwrap().to_string(), "write failed");
}

#[test]
fn plan_cannot_be_rebound_to_another_root_even_when_contents_match() {
    let host = MemoryFileHost::default();
    let target = target();
    let other_root = authority_root().join("other");
    let other_reader = FileReadAuthority::new(&other_root).unwrap();
    let other_writer = FileWriteAuthority::new(&other_root).unwrap();
    host.write(&write_authority(), &target, b"same").unwrap();
    host.write(&other_writer, &target, b"same").unwrap();
    let observed = observe(&host, &read_authority(), &target).unwrap();
    let planned = plan(observed, &Some(b"changed".to_vec()));
    let reads = host.read_count();
    let mutations = host.mutation_counts();
    for (reader, writer) in [
        (other_reader.clone(), other_writer.clone()),
        (read_authority(), other_writer.clone()),
        (other_reader.clone(), write_authority()),
    ] {
        assert_eq!(
            apply(&host, &reader, &writer, &planned)
                .unwrap_err()
                .code()
                .as_str(),
            "CON-MCONTENT-002"
        );
        assert_eq!(host.read_count(), reads);
        assert_eq!(host.mutation_counts(), mutations);
    }
    assert_eq!(
        observe(&host, &other_reader, &target).unwrap().contents(),
        Some(b"same".as_slice())
    );
    assert_eq!(
        apply(&host, &read_authority(), &write_authority(), &planned).unwrap(),
        ManagedContentApplyResult::Replaced
    );
    assert_eq!(
        observe(&host, &other_reader, &target).unwrap().contents(),
        Some(b"same".as_slice())
    );
}
