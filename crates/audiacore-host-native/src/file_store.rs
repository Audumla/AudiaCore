use crate::error::FileOperationError;
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use cap_std::fs::{Dir, File, OpenOptions};
#[cfg(unix)]
use cap_std::fs::{OpenOptionsExt, Permissions, PermissionsExt};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);
const TEMP_CREATE_ATTEMPTS: usize = 32;

fn io_error(operation: &'static str, path: &Path, source: io::Error) -> io::Error {
    io::Error::new(
        source.kind(),
        FileOperationError {
            operation,
            path: path.to_owned(),
            source,
        },
    )
}

fn temporary_path(path: &Path, id: u64) -> io::Result<PathBuf> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
    // A destination may itself have a staging-style name. Choose a disjoint
    // prefix, including on case-insensitive filesystems.
    let prefix = if name
        .to_string_lossy()
        .to_ascii_lowercase()
        .starts_with(".audiacore-")
    {
        ".audia-stage-"
    } else {
        ".audiacore-"
    };
    Ok(path.with_file_name(format!("{prefix}{}-{id}.tmp", std::process::id())))
}

fn next_temporary_path(path: &Path) -> io::Result<PathBuf> {
    let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    temporary_path(path, id)
}

fn create_temporary_file(dir: &Dir, path: &Path) -> io::Result<(PathBuf, File)> {
    for _ in 0..TEMP_CREATE_ATTEMPTS {
        let temp = next_temporary_path(path)?;
        if temp == path {
            continue;
        }
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        match dir.open_with(&temp, &options) {
            Ok(file) => return Ok((temp, file)),
            Err(source) if source.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(source) => return Err(io_error("create temporary file", &temp, source)),
        }
    }

    Err(io_error(
        "create temporary file",
        path,
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "exhausted temporary file name attempts",
        ),
    ))
}

struct TempGuard<'a> {
    dir: &'a Dir,
    path: Option<PathBuf>,
}

impl<'a> TempGuard<'a> {
    fn new(dir: &'a Dir, path: PathBuf) -> Self {
        Self {
            dir,
            path: Some(path),
        }
    }

    fn disarm(&mut self) {
        self.path = None;
    }
}

impl Drop for TempGuard<'_> {
    fn drop(&mut self) {
        if let Some(path) = self.path.as_ref() {
            let _ = self.dir.remove_file(path);
        }
    }
}

#[cfg(unix)]
fn sync_parent_directory(dir: &Dir, path: &Path) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("path has no parent: {path:?}"),
        )
    })?;
    let parent_dir = if parent.as_os_str().is_empty() {
        dir.try_clone()
            .map_err(|source| io_error("clone authority directory", parent, source))?
    } else {
        dir.open_dir(parent)
            .map_err(|source| io_error("open parent directory", parent, source))?
    };

    // cap-std may represent Dir with an O_PATH descriptor on Linux. O_PATH
    // descriptors are suitable capability anchors but cannot be fsync'd.
    // Re-open `.` through the already-resolved directory capability to obtain
    // a normal readable directory handle before syncing the rename metadata.
    parent_dir
        .open(".")
        .map_err(|source| io_error("open parent directory for sync", parent, source))?
        .sync_all()
        .map_err(|source| io_error("sync parent directory", parent, source))
}

pub(super) fn write_atomic(dir: &Dir, path: &Path, bytes: &[u8]) -> io::Result<()> {
    // Preserve ordinary Unix access bits, never copy set-ID bits to a new inode.
    #[cfg(unix)]
    let permissions = match dir.symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => Some(Permissions::from_mode(
            metadata.permissions().mode() & 0o777,
        )),
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    let (temp, mut file) = create_temporary_file(dir, path)?;
    let mut guard = TempGuard::new(dir, temp.clone());
    file.write_all(bytes)
        .map_err(|source| io_error("write temporary file", &temp, source))?;
    #[cfg(unix)]
    if let Some(permissions) = permissions {
        file.set_permissions(permissions)
            .map_err(|source| io_error("preserve destination permissions", &temp, source))?;
    }
    file.sync_all()
        .map_err(|source| io_error("sync temporary file", &temp, source))?;
    drop(file);

    dir.rename(&temp, dir, path)
        .map_err(|source| io_error("replace destination", path, source))?;
    guard.disarm();

    #[cfg(unix)]
    sync_parent_directory(dir, path)?;

    Ok(())
}

#[cfg(test)]
#[path = "../tests/unit/file_store.rs"]
mod tests;
