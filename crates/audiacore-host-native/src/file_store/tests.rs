use super::*;
use cap_std::{ambient_authority, fs::Dir};
use std::{fs, sync::Mutex};

static TEST_LOCK: Mutex<()> = Mutex::new(());

fn test_root(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "audiacore-native-file-store-{}-{name}",
        std::process::id()
    ))
}

fn open_root(path: &Path) -> Dir {
    Dir::open_ambient_dir(path, ambient_authority()).unwrap()
}

#[test]
fn atomic_write_creates_and_replaces_file() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("replace");
    let path = Path::new("state.bin");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let dir = open_root(&root);

    write_atomic(&dir, path, b"one").unwrap();
    write_atomic(&dir, path, b"two").unwrap();
    assert_eq!(fs::read(root.join(path)).unwrap(), b"two");

    drop(dir);
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn atomic_write_uses_private_creation_and_preserves_access_bits() {
    use std::os::unix::fs::PermissionsExt as _;
    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("permissions");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let dir = open_root(&root);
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
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn atomic_write_handles_nested_parent_directory() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("nested");
    let path = Path::new("nested/state.bin");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("nested")).unwrap();
    let dir = open_root(&root);

    write_atomic(&dir, path, b"nested").unwrap();
    assert_eq!(fs::read(root.join(path)).unwrap(), b"nested");

    drop(dir);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn temporary_name_collision_is_preserved_and_retried() {
    let _guard = TEST_LOCK.lock().unwrap();
    let root = test_root("collision");
    let path = Path::new("state.bin");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let dir = open_root(&root);

    let next_id = TEMP_COUNTER.load(Ordering::Relaxed);
    let collision = temporary_path(path, next_id).unwrap();
    fs::write(root.join(&collision), b"owned elsewhere").unwrap();

    write_atomic(&dir, path, b"state").unwrap();

    assert_eq!(fs::read(root.join(&collision)).unwrap(), b"owned elsewhere");
    assert_eq!(fs::read(root.join(path)).unwrap(), b"state");
    drop(dir);
    fs::remove_dir_all(root).unwrap();
}
