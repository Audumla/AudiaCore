use audiacore_host::{FileHost, FileReadAuthority, FileWriteAuthority};
use audiacore_host_native::{NativeFileHost, NativeHostError};
use std::path::{Path, PathBuf};
use std::{fs, sync::Mutex};

static TEST_LOCK: Mutex<()> = Mutex::new(());

fn test_root(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "audiacore-host-native-{}-{name}",
        std::process::id()
    ))
}

#[test]
fn optional_read_write_overwrite_and_remove_are_authority_mediated() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("round-trip");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();

    let host = NativeFileHost;
    let read = FileReadAuthority::new(&root).unwrap();
    let write = FileWriteAuthority::new(&root).unwrap();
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

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn absolute_target_beneath_root_uses_the_same_authority() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("absolute");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let target = root.join("state.bin");

    let host = NativeFileHost;
    let read = FileReadAuthority::new(&root).unwrap();
    let write = FileWriteAuthority::new(&root).unwrap();
    host.write(&write, &target, b"absolute").unwrap();
    assert_eq!(
        host.read_optional(&read, &target).unwrap(),
        Some(b"absolute".to_vec())
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn parent_escape_is_rejected_for_read_write_and_remove() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("escape-root");
    let outside = test_root("escape-outside");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("state.bin"), b"outside").unwrap();

    let escaped = PathBuf::from("..")
        .join(outside.file_name().unwrap())
        .join("state.bin");
    let host = NativeFileHost;
    let read = FileReadAuthority::new(&root).unwrap();
    let write = FileWriteAuthority::new(&root).unwrap();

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

    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(outside).unwrap();
}

#[test]
fn missing_leaf_requires_a_valid_existing_parent() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("missing-parent");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();

    let host = NativeFileHost;
    let read = FileReadAuthority::new(&root).unwrap();
    assert!(matches!(
        host.read_optional(&read, Path::new("missing/state.bin"))
            .unwrap_err(),
        NativeHostError::InspectTarget { .. }
    ));

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn authority_root_must_exist_as_a_directory_at_effect_time() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("root-file");
    let _ = fs::remove_file(&root);
    let _ = fs::remove_dir_all(&root);
    fs::write(&root, b"not a directory").unwrap();

    let host = NativeFileHost;
    let read = FileReadAuthority::new(&root).unwrap();
    assert!(matches!(
        host.read_optional(&read, Path::new("state.bin"))
            .unwrap_err(),
        NativeHostError::AuthorityRootNotDirectory(_)
    ));

    fs::remove_file(root).unwrap();
}

#[cfg(unix)]
#[test]
fn directory_symlink_escape_is_rejected() {
    use std::os::unix::fs::symlink;

    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("symlink-root");
    let outside = test_root("symlink-outside");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("state.bin"), b"outside").unwrap();
    symlink(&outside, root.join("escape")).unwrap();

    let host = NativeFileHost;
    let read = FileReadAuthority::new(&root).unwrap();
    let write = FileWriteAuthority::new(&root).unwrap();
    let escaped = root.join("escape").join("state.bin");

    assert!(host.read_optional(&read, &escaped).is_err());
    assert!(host.write(&write, &escaped, b"blocked").is_err());
    assert_eq!(fs::read(outside.join("state.bin")).unwrap(), b"outside");

    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(outside).unwrap();
}

#[cfg(unix)]
#[test]
fn symlink_leaf_is_never_replaced_or_removed() {
    use std::os::unix::fs::symlink;

    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("leaf-root");
    let outside = test_root("leaf-outside");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let outside_file = outside.join("state.bin");
    fs::write(&outside_file, b"outside").unwrap();
    let link = root.join("state.bin");
    symlink(&outside_file, &link).unwrap();

    let host = NativeFileHost;
    let write = FileWriteAuthority::new(&root).unwrap();
    assert!(matches!(
        host.write(&write, &link, b"blocked").unwrap_err(),
        NativeHostError::SymbolicLinkWriteTarget(_)
    ));
    assert!(matches!(
        host.remove(&write, &link).unwrap_err(),
        NativeHostError::SymbolicLinkWriteTarget(_)
    ));
    assert_eq!(fs::read(outside_file).unwrap(), b"outside");

    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(outside).unwrap();
}
