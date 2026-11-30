mod common;

use common::TempRoot;

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use audiacore_core::{Application, ApplicationId, CorrelationId};
use audiacore_events::{EventId, EventPolicy, EventStream, EventStreamId};
use audiacore_host::{FileReadAuthority, FileWriteAuthority};
use audiacore_host_native::NativeFileHost;
use audiacore_managed_content::{ManagedContentApplyResult, apply, observe, plan};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SmokeEvent {
    Applied(ManagedContentApplyResult),
}

struct SmokeComposition {
    host: NativeFileHost,
    read_authority: FileReadAuthority,
    write_authority: FileWriteAuthority,
    target: PathBuf,
    events: EventStream<SmokeEvent>,
}

#[test]
fn foundation_composes_across_crates() -> Result<(), Box<dyn Error>> {
    let root = TempRoot::new()?;
    let target_path = root.path().join("state.bin");

    let composition = SmokeComposition {
        host: NativeFileHost,
        read_authority: FileReadAuthority::new(root.path())?,
        write_authority: FileWriteAuthority::new(root.path())?,
        target: target_path.clone(),
        events: EventStream::new(
            EventStreamId::new("foundation-smoke")?,
            EventPolicy::unbounded(),
        ),
    };

    let mut application = Application::new(ApplicationId::new("audiacore-smoke")?, composition);
    let correlation = CorrelationId::new("smoke-run")?;
    let desired = Some(b"validated".to_vec());

    {
        let composition = application.composition_mut();

        let observed = observe(
            &composition.host,
            &composition.read_authority,
            &composition.target,
        )?;
        assert_eq!(observed.contents(), None);

        let create = plan(observed, &desired);
        let first = apply(
            &composition.host,
            &composition.read_authority,
            &composition.write_authority,
            &create,
        )?;
        assert_eq!(first, ManagedContentApplyResult::Created);

        let first_sequence = composition.events.append(
            EventId::new("apply-created")?,
            correlation.clone(),
            None,
            SmokeEvent::Applied(first),
        )?;
        assert_eq!(first_sequence.get(), 1);

        let observed = observe(
            &composition.host,
            &composition.read_authority,
            &composition.target,
        )?;
        assert_eq!(observed.contents(), desired.as_deref());

        let noop = plan(observed, &desired);
        let second = apply(
            &composition.host,
            &composition.read_authority,
            &composition.write_authority,
            &noop,
        )?;
        assert_eq!(second, ManagedContentApplyResult::Noop);

        let second_sequence = composition.events.append(
            EventId::new("apply-noop")?,
            correlation,
            None,
            SmokeEvent::Applied(second),
        )?;
        assert_eq!(second_sequence.get(), 2);
    }

    assert_eq!(application.id().as_str(), "audiacore-smoke");
    assert_eq!(fs::read(&target_path)?, b"validated");

    let events = &application.composition().events;
    assert_eq!(events.len(), 2);
    assert_eq!(
        events.last_sequence().map(|sequence| sequence.get()),
        Some(2)
    );

    let payloads = events
        .iter()
        .map(|event| *event.payload())
        .collect::<Vec<_>>();
    assert_eq!(
        payloads,
        vec![
            SmokeEvent::Applied(ManagedContentApplyResult::Created),
            SmokeEvent::Applied(ManagedContentApplyResult::Noop),
        ]
    );

    Ok(())
}

#[test]
fn native_stale_create_preserves_external_content() -> Result<(), Box<dyn Error>> {
    use audiacore_errors::CodedError;
    let root = TempRoot::new()?;
    let host = NativeFileHost;
    let reader = FileReadAuthority::new(root.path())?;
    let writer = FileWriteAuthority::new(root.path())?;
    let target = Path::new("state.bin");
    let observed = observe(&host, &reader, target)?;
    let planned = plan(observed, &Some(b"desired".to_vec()));
    fs::write(root.path().join("state.bin"), b"external")?;
    let error = apply(&host, &reader, &writer, &planned).unwrap_err();
    assert_eq!(error.code().as_str(), "CON-MCONTENT-001");
    assert_eq!(fs::read(root.path().join("state.bin"))?, b"external");
    Ok(())
}

#[test]
fn smoke_roots_are_unique_and_independently_owned() -> Result<(), Box<dyn Error>> {
    let mut roots = std::thread::scope(|scope| {
        (0..32)
            .map(|_| scope.spawn(TempRoot::new))
            .collect::<Vec<_>>()
            .into_iter()
            .map(|task| task.join().unwrap())
            .collect::<Result<Vec<_>, _>>()
    })?;
    let paths = roots
        .iter()
        .map(|root| root.path().to_owned())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(paths.len(), roots.len());
    let removed = roots.pop().unwrap();
    let removed_path = removed.path().to_owned();
    drop(removed);
    assert!(!removed_path.exists());
    assert!(roots.iter().all(|root| root.path().is_dir()));
    Ok(())
}

#[test]
fn native_observation_cannot_be_applied_to_another_root() -> Result<(), Box<dyn Error>> {
    use audiacore_errors::CodedError;
    let first = TempRoot::new()?;
    let second = TempRoot::new()?;
    let host = NativeFileHost;
    let target = Path::new("state.bin");
    for root in [&first, &second] {
        fs::write(root.path().join(target), b"same")?;
    }
    let observed = observe(&host, &FileReadAuthority::new(first.path())?, target)?;
    let planned = plan(observed, &Some(b"changed".to_vec()));
    let failure = apply(
        &host,
        &FileReadAuthority::new(second.path())?,
        &FileWriteAuthority::new(second.path())?,
        &planned,
    )
    .unwrap_err();
    assert_eq!(failure.code().as_str(), "CON-MCONTENT-002");
    for root in [&first, &second] {
        assert_eq!(fs::read(root.path().join(target))?, b"same");
    }
    Ok(())
}
