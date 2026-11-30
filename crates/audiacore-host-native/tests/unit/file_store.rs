use super::*;
use cap_std::{ambient_authority, fs::Dir};
use std::{fs, sync::Mutex};

static TEST_LOCK: Mutex<()> = Mutex::new(());

fn open_root(path: &Path) -> Dir {
    Dir::open_ambient_dir(path, ambient_authority()).unwrap()
}

#[test]
fn atomic_write_creates_and_replaces_file() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();
    let path = Path::new("state.bin");
    let dir = open_root(root);

    write_atomic(&dir, path, b"one").unwrap();
    write_atomic(&dir, path, b"two").unwrap();
    assert_eq!(fs::read(root.join(path)).unwrap(), b"two");

    drop(dir);
}

#[cfg(unix)]
#[test]
fn atomic_write_uses_private_creation_and_preserves_access_bits() {
    use std::os::unix::fs::PermissionsExt as _;
    let _guard = TEST_LOCK.lock().unwrap();
    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();
    let dir = open_root(root);
    let path = Path::new("private.toml");
    write_atomic(&dir, path, b"new").unwrap();
    let mode = || fs::metadata(root.join(path)).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode() & 0o077, 0);
    for expected in [0o600, 0o640, 0o644] {
        fs::set_permissions(root.join(path), fs::Permissions::from_mode(expected)).unwrap();
        write_atomic(&dir, path, b"replacement").unwrap();
        assert_eq!(mode(), expected);
    }
    drop(dir);
}

#[test]
fn atomic_write_handles_nested_parent_directory() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();
    let path = Path::new("nested/state.bin");
    fs::create_dir_all(root.join("nested")).unwrap();
    let dir = open_root(root);

    write_atomic(&dir, path, b"nested").unwrap();
    assert_eq!(fs::read(root.join(path)).unwrap(), b"nested");

    drop(dir);
}

#[test]
fn temporary_name_collision_is_preserved_and_retried() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root_fixture = tempfile::tempdir().unwrap();
    let root = root_fixture.path();
    let path = Path::new("state.bin");
    let dir = open_root(root);

    let next_id = TEMP_COUNTER.load(Ordering::Relaxed);
    let collision = temporary_path(path, next_id).unwrap();
    fs::write(root.join(&collision), b"owned elsewhere").unwrap();

    write_atomic(&dir, path, b"state").unwrap();

    assert_eq!(fs::read(root.join(&collision)).unwrap(), b"owned elsewhere");
    assert_eq!(fs::read(root.join(path)).unwrap(), b"state");
    drop(dir);
}

#[cfg(unix)]
#[test]
fn long_valid_leaf_names_can_be_replaced() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root = tempfile::tempdir().unwrap();
    let dir = open_root(root.path());
    let name = "a".repeat(250);
    let target = Path::new(&name);
    fs::write(root.path().join(target), b"old").unwrap();
    write_atomic(&dir, target, b"new").unwrap();
    assert_eq!(fs::read(root.path().join(target)).unwrap(), b"new");
}

#[test]
fn staging_style_destination_never_is_its_own_temporary_file() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root = tempfile::tempdir().unwrap();
    let dir = open_root(root.path());
    let next = TEMP_COUNTER.load(Ordering::Relaxed);
    let target = PathBuf::from(format!(".audiacore-{}-{next}.tmp", std::process::id()));
    assert_ne!(temporary_path(&target, next).unwrap(), target);
    write_atomic(&dir, &target, b"new").unwrap();
    assert_eq!(fs::read(root.path().join(target)).unwrap(), b"new");
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn contextual_io_error_preserves_original_os_error() {
    use std::error::Error;
    let original = io::Error::from_raw_os_error(2);
    let kind = original.kind();
    let error = io_error("write temporary file", Path::new("state"), original);
    assert_eq!(error.kind(), kind);
    assert!(error.to_string().contains("write temporary file"));
    let source = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
    assert_eq!(source.raw_os_error(), Some(2));
}
