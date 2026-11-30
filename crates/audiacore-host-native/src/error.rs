use std::{io, path::PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum NativeHostError {
    #[error("cannot open file authority root {path:?}")]
    OpenAuthorityRoot { path: PathBuf, source: io::Error },
    #[error("file authority root is not a directory: {0:?}")]
    AuthorityRootNotDirectory(PathBuf),
    #[error("cannot inspect file target {path:?}")]
    InspectTarget { path: PathBuf, source: io::Error },
    #[error("file target {path:?} is outside authority root {root:?}")]
    OutsideAuthority { root: PathBuf, path: PathBuf },
    #[error("file target has no file name: {0:?}")]
    MissingFileName(PathBuf),
    #[error("file write target is a symbolic link: {0:?}")]
    SymbolicLinkWriteTarget(PathBuf),
    #[error("file write target is a directory: {0:?}")]
    DirectoryWriteTarget(PathBuf),
    #[error("not a regular file: {0:?}")]
    UnsupportedFileType(PathBuf),
    #[error("cannot read file {path:?}")]
    ReadFile { path: PathBuf, source: io::Error },
    #[error("cannot atomically write file {path:?}")]
    WriteFile { path: PathBuf, source: io::Error },
    #[error("cannot remove file {path:?}")]
    RemoveFile { path: PathBuf, source: io::Error },
}

#[derive(Debug, thiserror::Error)]
pub enum NativeProcessError {
    #[error("cannot canonicalize process program {path:?}")]
    CanonicalizeProgram { path: PathBuf, source: io::Error },
    #[error("process program is not authorized: {0:?}")]
    ProgramNotAuthorized(PathBuf),
    #[error("cannot canonicalize process working directory {path:?}")]
    CanonicalizeCurrentDir { path: PathBuf, source: io::Error },
    #[error("process working directory is not a directory: {0:?}")]
    CurrentDirNotDirectory(PathBuf),
    #[error("cannot spawn process {program:?}")]
    Spawn { program: PathBuf, source: io::Error },
    #[error("cannot inspect process {pid}")]
    Inspect { pid: u32, source: io::Error },
    #[error("cannot wait for process {pid}")]
    Wait { pid: u32, source: io::Error },
    #[error("cannot terminate process {pid}")]
    Kill { pid: u32, source: io::Error },
}

#[derive(Debug, thiserror::Error)]
#[error("{operation} {path:?}: {source}")]
pub(super) struct FileOperationError {
    pub(super) operation: &'static str,
    pub(super) path: PathBuf,
    pub(super) source: io::Error,
}
