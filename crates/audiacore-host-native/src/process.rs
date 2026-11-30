use std::{
    error::Error,
    fmt, fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
};

use audiacore_host::{
    ProcessAuthority, ProcessChild, ProcessExit, ProcessHost, ProcessRequest, ProcessStdio,
};

#[derive(Debug, Default, Clone, Copy)]
pub struct NativeProcessHost;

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

fn canonical_program(path: &Path) -> Result<PathBuf, NativeProcessError> {
    fs::canonicalize(path).map_err(|source| NativeProcessError::CanonicalizeProgram {
        path: path.to_path_buf(),
        source,
    })
}

fn authorize_program(
    authority: &ProcessAuthority,
    requested: &Path,
) -> Result<PathBuf, NativeProcessError> {
    let requested = canonical_program(requested)?;
    let authorized = authority.programs().iter().any(|allowed| {
        fs::canonicalize(allowed)
            .map(|canonical| canonical == requested)
            .unwrap_or(false)
    });

    if authorized {
        Ok(requested)
    } else {
        Err(NativeProcessError::ProgramNotAuthorized(requested))
    }
}

fn canonical_current_dir(path: &Path) -> Result<PathBuf, NativeProcessError> {
    let canonical =
        fs::canonicalize(path).map_err(|source| NativeProcessError::CanonicalizeCurrentDir {
            path: path.to_path_buf(),
            source,
        })?;
    if canonical.is_dir() {
        Ok(canonical)
    } else {
        Err(NativeProcessError::CurrentDirNotDirectory(canonical))
    }
}

fn native_stdio(mode: ProcessStdio) -> Stdio {
    match mode {
        ProcessStdio::Pipe => Stdio::piped(),
        ProcessStdio::Null => Stdio::null(),
        ProcessStdio::Inherit => Stdio::inherit(),
    }
}

fn process_exit(status: ExitStatus) -> ProcessExit {
    ProcessExit::new(status.code(), status.success())
}

pub struct NativeProcess {
    child: Child,
}

impl NativeProcess {
    fn from_child(child: Child) -> Self {
        Self { child }
    }
}

impl ProcessChild for NativeProcess {
    type Error = NativeProcessError;

    fn id(&self) -> u32 {
        self.child.id()
    }

    fn take_stdin(&mut self) -> Option<Box<dyn Write + Send>> {
        self.child
            .stdin
            .take()
            .map(|stdin| Box::new(stdin) as Box<dyn Write + Send>)
    }

    fn take_stdout(&mut self) -> Option<Box<dyn Read + Send>> {
        self.child
            .stdout
            .take()
            .map(|stdout| Box::new(stdout) as Box<dyn Read + Send>)
    }

    fn take_stderr(&mut self) -> Option<Box<dyn Read + Send>> {
        self.child
            .stderr
            .take()
            .map(|stderr| Box::new(stderr) as Box<dyn Read + Send>)
    }

    fn try_wait(&mut self) -> Result<Option<ProcessExit>, Self::Error> {
        let pid = self.id();
        self.child
            .try_wait()
            .map(|status| status.map(process_exit))
            .map_err(|source| NativeProcessError::Inspect { pid, source })
    }

    fn wait(&mut self) -> Result<ProcessExit, Self::Error> {
        let pid = self.id();
        self.child
            .wait()
            .map(process_exit)
            .map_err(|source| NativeProcessError::Wait { pid, source })
    }

    fn kill(&mut self) -> Result<(), Self::Error> {
        let pid = self.id();
        if self.try_wait()?.is_some() {
            return Ok(());
        }
        self.child
            .kill()
            .map_err(|source| NativeProcessError::Kill { pid, source })
    }
}

impl Drop for NativeProcess {
    fn drop(&mut self) {
        match self.child.try_wait() {
            Ok(Some(_)) => {}
            Ok(None) | Err(_) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
            }
        }
    }
}

impl ProcessHost for NativeProcessHost {
    type Error = NativeProcessError;
    type Child = NativeProcess;

    fn spawn(
        &self,
        authority: &ProcessAuthority,
        request: ProcessRequest,
    ) -> Result<Self::Child, Self::Error> {
        let program = authorize_program(authority, request.program())?;
        let current_dir = request
            .current_dir()
            .map(canonical_current_dir)
            .transpose()?;

        let mut command = Command::new(&program);
        command.args(request.args());
        command.stdin(native_stdio(request.stdin_mode()));
        command.stdout(native_stdio(request.stdout_mode()));
        command.stderr(native_stdio(request.stderr_mode()));

        if let Some(current_dir) = current_dir {
            command.current_dir(current_dir);
        }
        if !request.inherits_environment() {
            command.env_clear();
        }
        for (key, value) in request.environment() {
            command.env(key, value.expose());
        }

        let child = command
            .spawn()
            .map_err(|source| NativeProcessError::Spawn {
                program: program.clone(),
                source,
            })?;
        Ok(NativeProcess::from_child(child))
    }
}
