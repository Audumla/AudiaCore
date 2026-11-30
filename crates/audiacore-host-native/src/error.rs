use std::{error::Error, fmt, io, path::PathBuf};

#[derive(Debug)]
pub enum NativeHostError {
    OpenAuthorityRoot { path: PathBuf, source: io::Error },
    AuthorityRootNotDirectory(PathBuf),
    InspectTarget { path: PathBuf, source: io::Error },
    OutsideAuthority { root: PathBuf, path: PathBuf },
    MissingFileName(PathBuf),
    SymbolicLinkWriteTarget(PathBuf),
    DirectoryWriteTarget(PathBuf),
    UnsupportedFileType(PathBuf),
    ReadFile { path: PathBuf, source: io::Error },
    WriteFile { path: PathBuf, source: io::Error },
    RemoveFile { path: PathBuf, source: io::Error },
}

impl fmt::Display for NativeHostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OpenAuthorityRoot { path, .. } => {
                write!(f, "cannot open file authority root {path:?}")
            }
            Self::AuthorityRootNotDirectory(path) => {
                write!(f, "file authority root is not a directory: {path:?}")
            }
            Self::InspectTarget { path, .. } => write!(f, "cannot inspect file target {path:?}"),
            Self::OutsideAuthority { root, path } => {
                write!(f, "file target {path:?} is outside authority root {root:?}")
            }
            Self::MissingFileName(path) => write!(f, "file target has no file name: {path:?}"),
            Self::SymbolicLinkWriteTarget(path) => {
                write!(f, "file write target is a symbolic link: {path:?}")
            }
            Self::DirectoryWriteTarget(path) => {
                write!(f, "file write target is a directory: {path:?}")
            }
            Self::UnsupportedFileType(path) => write!(f, "not a regular file: {path:?}"),
            Self::ReadFile { path, .. } => write!(f, "cannot read file {path:?}"),
            Self::WriteFile { path, .. } => write!(f, "cannot atomically write file {path:?}"),
            Self::RemoveFile { path, .. } => write!(f, "cannot remove file {path:?}"),
        }
    }
}

impl Error for NativeHostError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::OpenAuthorityRoot { source, .. }
            | Self::InspectTarget { source, .. }
            | Self::ReadFile { source, .. }
            | Self::WriteFile { source, .. }
            | Self::RemoveFile { source, .. } => Some(source),
            Self::AuthorityRootNotDirectory(_)
            | Self::OutsideAuthority { .. }
            | Self::MissingFileName(_)
            | Self::SymbolicLinkWriteTarget(_)
            | Self::DirectoryWriteTarget(_)
            | Self::UnsupportedFileType(_) => None,
        }
    }
}

#[derive(Debug)]
pub enum NativeProcessError {
    CanonicalizeProgram { path: PathBuf, source: io::Error },
    ProgramNotAuthorized(PathBuf),
    CanonicalizeCurrentDir { path: PathBuf, source: io::Error },
    CurrentDirNotDirectory(PathBuf),
    Spawn { program: PathBuf, source: io::Error },
    Inspect { pid: u32, source: io::Error },
    Wait { pid: u32, source: io::Error },
    Kill { pid: u32, source: io::Error },
}

impl fmt::Display for NativeProcessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CanonicalizeProgram { path, .. } => {
                write!(f, "cannot canonicalize process program {path:?}")
            }
            Self::ProgramNotAuthorized(path) => {
                write!(f, "process program is not authorized: {path:?}")
            }
            Self::CanonicalizeCurrentDir { path, .. } => {
                write!(f, "cannot canonicalize process working directory {path:?}")
            }
            Self::CurrentDirNotDirectory(path) => {
                write!(f, "process working directory is not a directory: {path:?}")
            }
            Self::Spawn { program, .. } => write!(f, "cannot spawn process {program:?}"),
            Self::Inspect { pid, .. } => write!(f, "cannot inspect process {pid}"),
            Self::Wait { pid, .. } => write!(f, "cannot wait for process {pid}"),
            Self::Kill { pid, .. } => write!(f, "cannot terminate process {pid}"),
        }
    }
}

impl Error for NativeProcessError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::CanonicalizeProgram { source, .. }
            | Self::CanonicalizeCurrentDir { source, .. }
            | Self::Spawn { source, .. }
            | Self::Inspect { source, .. }
            | Self::Wait { source, .. }
            | Self::Kill { source, .. } => Some(source),
            Self::ProgramNotAuthorized(_) | Self::CurrentDirNotDirectory(_) => None,
        }
    }
}
