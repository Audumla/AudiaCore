use audiacore_host::{FileHost, FileReadAuthority, FileWriteAuthority};
use audiacore_host_native::{NativeFileHost, NativeHostError};
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn optional_read_write_overwrite_and_remove_are_authority_mediated() {
    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();

    let host = NativeFileHost;
    let read = FileReadAuthority::new(root).unwrap();
    let write = FileWriteAuthority::new(root).unwrap();
    let relative = Path::new("state.bin");

    assert_eq!(host.read_optional(&read, relative).unwrap(), None);
    host.write(&write, relative, b"one").unwrap();
    host.write(&write, relative, b"two").unwrap();
    assert_eq!(
        host.read_optional(&read, relative).unwrap(),
        Some(b"two".to_vec())
    );
    host.remove(&write, relative).unwrap();
    assert_eq!(host.read_optional(&read, relative).unwrap(), None);
}

#[test]
fn absolute_target_beneath_root_uses_the_same_authority() {
    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();
    let target = root.join("state.bin");

    let host = NativeFileHost;
    let read = FileReadAuthority::new(root).unwrap();
    let write = FileWriteAuthority::new(root).unwrap();
    host.write(&write, &target, b"absolute").unwrap();
    assert_eq!(
        host.read_optional(&read, &target).unwrap(),
        Some(b"absolute".to_vec())
    );
}

#[test]
fn parent_escape_is_rejected_for_read_write_and_remove() {
    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();
    let outside_fixture = tempfile::tempdir().unwrap();
    let outside = outside_fixture.path();
    fs::write(outside.join("state.bin"), b"outside").unwrap();

    let escaped = PathBuf::from("..")
        .join(outside.file_name().unwrap())
        .join("state.bin");
    let host = NativeFileHost;
    let read = FileReadAuthority::new(root).unwrap();
    let write = FileWriteAuthority::new(root).unwrap();

    assert!(matches!(
        host.read_optional(&read, &escaped).unwrap_err(),
        NativeHostError::OutsideAuthority { .. }
    ));
    assert!(matches!(
        host.write(&write, &escaped, b"blocked").unwrap_err(),
        NativeHostError::OutsideAuthority { .. }
    ));
    assert!(matches!(
        host.remove(&write, &escaped).unwrap_err(),
        NativeHostError::OutsideAuthority { .. }
    ));
    assert_eq!(fs::read(outside.join("state.bin")).unwrap(), b"outside");
}

#[test]
fn missing_leaf_requires_a_valid_existing_parent() {
    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();

    let host = NativeFileHost;
    let read = FileReadAuthority::new(root).unwrap();
    assert!(matches!(
        host.read_optional(&read, Path::new("missing/state.bin"))
            .unwrap_err(),
        NativeHostError::InspectTarget { .. }
    ));
}

#[test]
fn authority_root_must_exist_as_a_directory_at_effect_time() {
    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();
    let root = root.join("not-directory");
    fs::write(&root, b"not a directory").unwrap();

    let host = NativeFileHost;
    let read = FileReadAuthority::new(&root).unwrap();
    assert!(matches!(
        host.read_optional(&read, Path::new("state.bin"))
            .unwrap_err(),
        NativeHostError::AuthorityRootNotDirectory(_)
    ));
}

#[cfg(unix)]
#[test]
fn directory_symlink_escape_is_rejected() {
    use std::os::unix::fs::symlink;

    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();
    let outside_fixture = tempfile::tempdir().unwrap();
    let outside = outside_fixture.path();
    fs::write(outside.join("state.bin"), b"outside").unwrap();
    symlink(outside, root.join("escape")).unwrap();

    let host = NativeFileHost;
    let read = FileReadAuthority::new(root).unwrap();
    let write = FileWriteAuthority::new(root).unwrap();
    let escaped = root.join("escape").join("state.bin");

    assert!(host.read_optional(&read, &escaped).is_err());
    assert!(host.write(&write, &escaped, b"blocked").is_err());
    assert_eq!(fs::read(outside.join("state.bin")).unwrap(), b"outside");
}

#[cfg(unix)]
#[test]
fn symlink_leaf_is_never_replaced_or_removed() {
    use std::os::unix::fs::symlink;

    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();
    let outside_fixture = tempfile::tempdir().unwrap();
    let outside = outside_fixture.path();
    let outside_file = outside.join("state.bin");
    fs::write(&outside_file, b"outside").unwrap();
    let link = root.join("state.bin");
    symlink(&outside_file, &link).unwrap();

    let host = NativeFileHost;
    let write = FileWriteAuthority::new(root).unwrap();
    assert!(matches!(
        host.write(&write, &link, b"blocked").unwrap_err(),
        NativeHostError::SymbolicLinkWriteTarget(_)
    ));
    assert!(matches!(
        host.remove(&write, &link).unwrap_err(),
        NativeHostError::SymbolicLinkWriteTarget(_)
    ));
    assert_eq!(fs::read(outside_file).unwrap(), b"outside");
}

#[test]
fn directory_is_rejected_as_a_file() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("directory")).unwrap();
    let reader = FileReadAuthority::new(root.path()).unwrap();
    let writer = FileWriteAuthority::new(root.path()).unwrap();
    let target = Path::new("directory");
    assert!(matches!(
        NativeFileHost.read_optional(&reader, target),
        Err(NativeHostError::UnsupportedFileType(_))
    ));
    assert!(matches!(
        NativeFileHost.write(&writer, target, b"blocked"),
        Err(NativeHostError::DirectoryWriteTarget(_))
    ));
    assert!(matches!(
        NativeFileHost.remove(&writer, target),
        Err(NativeHostError::DirectoryWriteTarget(_))
    ));
}

#[cfg(unix)]
#[test]
fn special_file_is_rejected_without_blocking_or_mutation() {
    use std::os::unix::fs::{FileTypeExt, symlink};
    use std::{process::Command, sync::mpsc, thread, time::Duration};
    let root = tempfile::tempdir().unwrap();
    let fifo = root.path().join("fifo");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    symlink("fifo", root.path().join("link")).unwrap();
    let reader = FileReadAuthority::new(root.path()).unwrap();
    let writer = FileWriteAuthority::new(root.path()).unwrap();
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        let direct = NativeFileHost.read_optional(&reader, Path::new("fifo"));
        let linked = NativeFileHost.read_optional(&reader, Path::new("link"));
        tx.send((direct, linked)).unwrap();
    });
    let (direct, linked) = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("special file read blocked");
    worker.join().unwrap();
    assert!(matches!(
        direct,
        Err(NativeHostError::UnsupportedFileType(_))
    ));
    assert!(matches!(
        linked,
        Err(NativeHostError::UnsupportedFileType(_))
    ));
    assert!(matches!(
        NativeFileHost.write(&writer, Path::new("fifo"), b"blocked"),
        Err(NativeHostError::UnsupportedFileType(_))
    ));
    assert!(matches!(
        NativeFileHost.remove(&writer, Path::new("fifo")),
        Err(NativeHostError::UnsupportedFileType(_))
    ));
    assert!(fs::symlink_metadata(fifo).unwrap().file_type().is_fifo());
}

#[cfg(unix)]
#[test]
fn regular_file_symlink_within_scope_can_be_read() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("regular"), b"data").unwrap();
    symlink("regular", root.path().join("link")).unwrap();
    symlink("missing", root.path().join("dangling")).unwrap();
    let reader = FileReadAuthority::new(root.path()).unwrap();
    assert_eq!(
        NativeFileHost
            .read_optional(&reader, Path::new("link"))
            .unwrap(),
        Some(b"data".to_vec())
    );
    assert!(
        NativeFileHost
            .read_optional(&reader, Path::new("dangling"))
            .is_err()
    );
}

#[test]
fn native_error_preserves_diagnostic_and_source() {
    use std::{error::Error, io};
    let error = NativeHostError::ReadFile {
        path: PathBuf::from("state.bin"),
        source: io::Error::new(io::ErrorKind::PermissionDenied, "synthetic source"),
    };
    assert_eq!(error.to_string(), "cannot read file \"state.bin\"");
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::PermissionDenied
    );
}

#[test]
fn ambiguous_parent_components_never_retarget_a_file() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("nested")).unwrap();
    fs::write(root.path().join("state.bin"), b"original").unwrap();
    let reader = FileReadAuthority::new(root.path()).unwrap();
    let writer = FileWriteAuthority::new(root.path()).unwrap();
    for target in [
        PathBuf::from("nested/../state.bin"),
        root.path().join("nested/../state.bin"),
    ] {
        assert!(matches!(
            NativeFileHost.read_optional(&reader, &target),
            Err(NativeHostError::OutsideAuthority { .. })
        ));
        assert!(matches!(
            NativeFileHost.write(&writer, &target, b"blocked"),
            Err(NativeHostError::OutsideAuthority { .. })
        ));
        assert!(matches!(
            NativeFileHost.remove(&writer, &target),
            Err(NativeHostError::OutsideAuthority { .. })
        ));
    }
    assert_eq!(
        fs::read(root.path().join("state.bin")).unwrap(),
        b"original"
    );
}

#[cfg(unix)]
#[test]
fn parent_component_after_contained_symlink_is_rejected() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("a/b")).unwrap();
    fs::write(root.path().join("a/state"), b"nested").unwrap();
    fs::write(root.path().join("state"), b"root").unwrap();
    symlink("a/b", root.path().join("link")).unwrap();
    let reader = FileReadAuthority::new(root.path()).unwrap();
    let writer = FileWriteAuthority::new(root.path()).unwrap();
    let target = Path::new("link/../state");
    assert!(NativeFileHost.read_optional(&reader, target).is_err());
    assert!(NativeFileHost.write(&writer, target, b"blocked").is_err());
    assert!(NativeFileHost.remove(&writer, target).is_err());
    assert_eq!(fs::read(root.path().join("state")).unwrap(), b"root");
    assert_eq!(fs::read(root.path().join("a/state")).unwrap(), b"nested");
}
