use audiacore_errors::{CodedError, ErrorCode};
use std::{
    error::Error,
    fmt,
    path::{Path, PathBuf},
};

const FILE_ROOT_NOT_ABSOLUTE: ErrorCode = ErrorCode::new("VAL-HOST-FILE-001");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileAuthorityError {
    RootNotAbsolute(PathBuf),
}

impl CodedError for FileAuthorityError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::RootNotAbsolute(_) => FILE_ROOT_NOT_ABSOLUTE,
        }
    }
}

impl fmt::Display for FileAuthorityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RootNotAbsolute(path) => {
                write!(f, "file authority root must be absolute: {path:?}")
            }
        }
    }
}

impl Error for FileAuthorityError {}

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

/// Minimal byte-oriented filesystem effect boundary.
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
