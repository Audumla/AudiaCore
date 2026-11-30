use audiacore_host::{FileHost, FileReadAuthority, FileWriteAuthority};
use audiacore_managed_content::ManagedContentTarget;
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

#[derive(Default)]
pub struct MemoryFileHost {
    files: Mutex<BTreeMap<PathBuf, Vec<u8>>>,
    writes: AtomicUsize,
    removes: AtomicUsize,
}

impl MemoryFileHost {
    pub fn mutation_counts(&self) -> (usize, usize) {
        (
            self.writes.load(Ordering::Relaxed),
            self.removes.load(Ordering::Relaxed),
        )
    }
}

impl FileHost for MemoryFileHost {
    type Error = io::Error;

    fn read_optional(
        &self,
        _authority: &FileReadAuthority,
        path: &Path,
    ) -> Result<Option<Vec<u8>>, Self::Error> {
        Ok(self.files.lock().unwrap().get(path).cloned())
    }

    fn write(
        &self,
        _authority: &FileWriteAuthority,
        path: &Path,
        bytes: &[u8],
    ) -> Result<(), Self::Error> {
        self.writes.fetch_add(1, Ordering::Relaxed);
        self.files
            .lock()
            .unwrap()
            .insert(path.to_path_buf(), bytes.to_vec());
        Ok(())
    }

    fn remove(&self, _authority: &FileWriteAuthority, path: &Path) -> Result<(), Self::Error> {
        self.removes.fetch_add(1, Ordering::Relaxed);
        self.files.lock().unwrap().remove(path);
        Ok(())
    }
}

pub struct FailingFileHost {
    pub fail_read: bool,
}

impl FileHost for FailingFileHost {
    type Error = io::Error;

    fn read_optional(
        &self,
        _authority: &FileReadAuthority,
        _path: &Path,
    ) -> Result<Option<Vec<u8>>, Self::Error> {
        if self.fail_read {
            Err(io::Error::other("observe failed"))
        } else {
            Ok(None)
        }
    }

    fn write(
        &self,
        _authority: &FileWriteAuthority,
        _path: &Path,
        _bytes: &[u8],
    ) -> Result<(), Self::Error> {
        Err(io::Error::other("write failed"))
    }

    fn remove(&self, _authority: &FileWriteAuthority, _path: &Path) -> Result<(), Self::Error> {
        Err(io::Error::other("remove failed"))
    }
}

#[cfg(windows)]
pub fn authority_root() -> PathBuf {
    PathBuf::from(r"C:\audiacore-managed-content-test")
}

#[cfg(not(windows))]
pub fn authority_root() -> PathBuf {
    PathBuf::from("/audiacore-managed-content-test")
}

pub fn read_authority() -> FileReadAuthority {
    FileReadAuthority::new(authority_root()).unwrap()
}

pub fn write_authority() -> FileWriteAuthority {
    FileWriteAuthority::new(authority_root()).unwrap()
}

pub fn target() -> ManagedContentTarget {
    ManagedContentTarget::new("app.conf")
}
