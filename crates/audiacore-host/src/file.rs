pub use crate::error::FileAuthorityError;
use std::{
    error::Error,
    path::{Path, PathBuf},
};

/// Permission to observe files beneath one explicit root.
///
/// This type intentionally exposes no lexical `allows(path)` helper. Safe
/// containment depends on symlink-aware checks at the effect boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileReadAuthority {
    root: PathBuf,
}

impl FileReadAuthority {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, FileAuthorityError> {
        let root = root.into();
        validate_file_root(&root)?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
}

/// Permission to create, replace or remove files beneath one explicit root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileWriteAuthority {
    root: PathBuf,
}

impl FileWriteAuthority {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, FileAuthorityError> {
        let root = root.into();
        validate_file_root(&root)?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
}

fn validate_file_root(root: &Path) -> Result<(), FileAuthorityError> {
    if root.is_absolute() {
        Ok(())
    } else {
        Err(FileAuthorityError::RootNotAbsolute(root.to_path_buf()))
    }
}

/// Minimal whole-regular-file effect boundary. Unsupported file types are errors.
/// Native requests accept relative paths or absolute paths under the granted root;
/// parent-directory components are rejected rather than collapsed.
/// A native implementation may read a contained link to a regular file, but
/// must not write through or remove a symbolic-link leaf.
pub trait FileHost: Send + Sync {
    type Error: Error + Send + Sync + 'static;

    fn read_optional(
        &self,
        authority: &FileReadAuthority,
        path: &Path,
    ) -> Result<Option<Vec<u8>>, Self::Error>;

    fn write(
        &self,
        authority: &FileWriteAuthority,
        path: &Path,
        bytes: &[u8],
    ) -> Result<(), Self::Error>;

    fn remove(&self, authority: &FileWriteAuthority, path: &Path) -> Result<(), Self::Error>;
}
