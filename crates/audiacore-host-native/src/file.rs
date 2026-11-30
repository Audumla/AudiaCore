use super::file_store;
use std::{
    error::Error,
    fmt, io,
    path::{Component, Path, PathBuf},
};

use audiacore_host::{FileHost, FileReadAuthority, FileWriteAuthority};
use cap_std::{ambient_authority, fs::Dir};

#[derive(Debug, Default, Clone, Copy)]
pub struct NativeFileHost;

#[derive(Debug)]
pub enum NativeHostError {
    OpenAuthorityRoot { path: PathBuf, source: io::Error },
    AuthorityRootNotDirectory(PathBuf),
    InspectTarget { path: PathBuf, source: io::Error },
    OutsideAuthority { root: PathBuf, path: PathBuf },
    MissingFileName(PathBuf),
    SymbolicLinkWriteTarget(PathBuf),
    DirectoryWriteTarget(PathBuf),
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
            | Self::DirectoryWriteTarget(_) => None,
        }
    }
}

fn open_authority_root(root: &Path) -> Result<Dir, NativeHostError> {
    match Dir::open_ambient_dir(root, ambient_authority()) {
        Ok(dir) => Ok(dir),
        Err(source) if source.kind() == io::ErrorKind::NotADirectory => Err(
            NativeHostError::AuthorityRootNotDirectory(root.to_path_buf()),
        ),
        Err(source) => Err(NativeHostError::OpenAuthorityRoot {
            path: root.to_path_buf(),
            source,
        }),
    }
}

fn outside_authority(root: &Path, path: &Path) -> NativeHostError {
    NativeHostError::OutsideAuthority {
        root: root.to_path_buf(),
        path: path.to_path_buf(),
    }
}

/// Convert caller path syntax into a normalized path relative to the granted
/// root. `cap_std::fs::Dir` remains the effect-time containment boundary.
fn relative_target(root: &Path, path: &Path) -> Result<PathBuf, NativeHostError> {
    let candidate = if path.is_absolute() {
        path.strip_prefix(root)
            .map_err(|_| outside_authority(root, path))?
    } else {
        path
    };

    let mut relative = PathBuf::new();
    for component in candidate.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => relative.push(part),
            Component::ParentDir => {
                if !relative.pop() {
                    return Err(outside_authority(root, path));
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(outside_authority(root, path));
            }
        }
    }
    Ok(relative)
}

fn display_target(root: &Path, relative: &Path) -> PathBuf {
    root.join(relative)
}

fn ensure_parent_directory(
    dir: &Dir,
    relative: &Path,
    display: &Path,
) -> Result<(), NativeHostError> {
    let parent = relative
        .parent()
        .ok_or_else(|| NativeHostError::MissingFileName(display.to_path_buf()))?;
    if parent.as_os_str().is_empty() {
        return Ok(());
    }

    dir.open_dir(parent)
        .map(|_| ())
        .map_err(|source| NativeHostError::InspectTarget {
            path: display.to_path_buf(),
            source,
        })
}

fn inspect_write_target(dir: &Dir, relative: &Path, display: &Path) -> Result<(), NativeHostError> {
    if relative.file_name().is_none() {
        return Err(NativeHostError::MissingFileName(display.to_path_buf()));
    }

    match dir.symlink_metadata(relative) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(
            NativeHostError::SymbolicLinkWriteTarget(display.to_path_buf()),
        ),
        Ok(metadata) if metadata.is_dir() => {
            Err(NativeHostError::DirectoryWriteTarget(display.to_path_buf()))
        }
        Ok(_) => Ok(()),
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            ensure_parent_directory(dir, relative, display)
        }
        Err(source) => Err(NativeHostError::InspectTarget {
            path: display.to_path_buf(),
            source,
        }),
    }
}

impl FileHost for NativeFileHost {
    type Error = NativeHostError;

    fn read_optional(
        &self,
        authority: &FileReadAuthority,
        path: &Path,
    ) -> Result<Option<Vec<u8>>, Self::Error> {
        let dir = open_authority_root(authority.root())?;
        let relative = relative_target(authority.root(), path)?;
        let display = display_target(authority.root(), &relative);

        match dir.symlink_metadata(&relative) {
            Ok(_) => {
                let read = dir.read(&relative);
                let bytes = read.map_err(|source| NativeHostError::ReadFile {
                    path: display,
                    source,
                })?;
                Ok(Some(bytes))
            }
            Err(source) if source.kind() == io::ErrorKind::NotFound => {
                ensure_parent_directory(&dir, &relative, &display)?;
                Ok(None)
            }
            Err(source) => Err(NativeHostError::InspectTarget {
                path: display,
                source,
            }),
        }
    }

    fn write(
        &self,
        authority: &FileWriteAuthority,
        path: &Path,
        bytes: &[u8],
    ) -> Result<(), Self::Error> {
        let dir = open_authority_root(authority.root())?;
        let relative = relative_target(authority.root(), path)?;
        let display = display_target(authority.root(), &relative);
        inspect_write_target(&dir, &relative, &display)?;
        file_store::write_atomic(&dir, &relative, bytes).map_err(|source| {
            NativeHostError::WriteFile {
                path: display,
                source,
            }
        })
    }

    fn remove(&self, authority: &FileWriteAuthority, path: &Path) -> Result<(), Self::Error> {
        let dir = open_authority_root(authority.root())?;
        let relative = relative_target(authority.root(), path)?;
        let display = display_target(authority.root(), &relative);
        inspect_write_target(&dir, &relative, &display)?;
        dir.remove_file(&relative)
            .map_err(|source| NativeHostError::RemoveFile {
                path: display,
                source,
            })
    }
}
