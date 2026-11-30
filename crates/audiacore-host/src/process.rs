use audiacore_errors::{CodedError, ErrorCode};
use audiacore_sensitive::Sensitive;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    ffi::{OsStr, OsString},
    fmt,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const PROCESS_PROGRAM_NOT_ABSOLUTE: ErrorCode = ErrorCode::new("VAL-HOST-PROCESS-001");
const PROCESS_CURRENT_DIR_NOT_ABSOLUTE: ErrorCode = ErrorCode::new("VAL-HOST-PROCESS-002");
const PROCESS_ENVIRONMENT_KEY_EMPTY: ErrorCode = ErrorCode::new("VAL-HOST-PROCESS-003");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessContractError {
    ProgramNotAbsolute(PathBuf),
    CurrentDirNotAbsolute(PathBuf),
    EmptyEnvironmentKey,
}

impl CodedError for ProcessContractError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::ProgramNotAbsolute(_) => PROCESS_PROGRAM_NOT_ABSOLUTE,
            Self::CurrentDirNotAbsolute(_) => PROCESS_CURRENT_DIR_NOT_ABSOLUTE,
            Self::EmptyEnvironmentKey => PROCESS_ENVIRONMENT_KEY_EMPTY,
        }
    }
}

impl fmt::Display for ProcessContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProgramNotAbsolute(path) => {
                write!(f, "process program path must be absolute: {path:?}")
            }
            Self::CurrentDirNotAbsolute(path) => {
                write!(f, "process working directory must be absolute: {path:?}")
            }
            Self::EmptyEnvironmentKey => f.write_str("process environment key must not be empty"),
        }
    }
}

impl Error for ProcessContractError {}

/// Permission to launch a bounded set of executable paths.
///
/// This is launch authority only. It does not sandbox the resulting process or
/// constrain the operating-system authority inherited by the child account.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcessAuthority {
    programs: BTreeSet<PathBuf>,
}

impl ProcessAuthority {
    pub fn new(programs: impl IntoIterator<Item = PathBuf>) -> Result<Self, ProcessContractError> {
        let mut validated = BTreeSet::new();
        for program in programs {
            validate_program_path(&program)?;
            validated.insert(program);
        }
        Ok(Self {
            programs: validated,
        })
    }

    pub fn programs(&self) -> &BTreeSet<PathBuf> {
        &self.programs
    }
}

fn validate_program_path(program: &Path) -> Result<(), ProcessContractError> {
    if program.is_absolute() {
        Ok(())
    } else {
        Err(ProcessContractError::ProgramNotAbsolute(
            program.to_path_buf(),
        ))
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProcessStdio {
    #[default]
    Pipe,
    Null,
    Inherit,
}

/// Description of one child launch.
///
/// Environment values are sensitive by construction. Ambient environment
/// inheritance is disabled by default and must be explicitly requested.
pub struct ProcessRequest {
    program: PathBuf,
    args: Vec<OsString>,
    current_dir: Option<PathBuf>,
    environment: BTreeMap<OsString, Sensitive<OsString>>,
    inherit_environment: bool,
    stdin: ProcessStdio,
    stdout: ProcessStdio,
    stderr: ProcessStdio,
}

impl ProcessRequest {
    pub fn new(program: impl Into<PathBuf>) -> Result<Self, ProcessContractError> {
        let program = program.into();
        validate_program_path(&program)?;
        Ok(Self {
            program,
            args: Vec::new(),
            current_dir: None,
            environment: BTreeMap::new(),
            inherit_environment: false,
            stdin: ProcessStdio::Pipe,
            stdout: ProcessStdio::Pipe,
            stderr: ProcessStdio::Pipe,
        })
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    pub fn args(&self) -> &[OsString] {
        &self.args
    }

    pub fn current_dir(&self) -> Option<&Path> {
        self.current_dir.as_deref()
    }

    pub fn environment(&self) -> impl Iterator<Item = (&OsStr, &Sensitive<OsString>)> {
        self.environment
            .iter()
            .map(|(key, value)| (key.as_os_str(), value))
    }

    pub const fn inherits_environment(&self) -> bool {
        self.inherit_environment
    }

    pub const fn stdin_mode(&self) -> ProcessStdio {
        self.stdin
    }

    pub const fn stdout_mode(&self) -> ProcessStdio {
        self.stdout
    }

    pub const fn stderr_mode(&self) -> ProcessStdio {
        self.stderr
    }

    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.args.push(arg.into());
        self
    }

    pub fn args_from(mut self, args: impl IntoIterator<Item = OsString>) -> Self {
        self.args.extend(args);
        self
    }

    pub fn current_dir_path(
        mut self,
        path: impl Into<PathBuf>,
    ) -> Result<Self, ProcessContractError> {
        let path = path.into();
        if !path.is_absolute() {
            return Err(ProcessContractError::CurrentDirNotAbsolute(path));
        }
        self.current_dir = Some(path);
        Ok(self)
    }

    pub fn env_secret(
        mut self,
        key: impl Into<OsString>,
        value: Sensitive<OsString>,
    ) -> Result<Self, ProcessContractError> {
        let key = key.into();
        if key.as_os_str().is_empty() {
            return Err(ProcessContractError::EmptyEnvironmentKey);
        }
        self.environment.insert(key, value);
        Ok(self)
    }

    pub const fn inherit_environment(mut self, inherit: bool) -> Self {
        self.inherit_environment = inherit;
        self
    }

    pub const fn stdin(mut self, mode: ProcessStdio) -> Self {
        self.stdin = mode;
        self
    }

    pub const fn stdout(mut self, mode: ProcessStdio) -> Self {
        self.stdout = mode;
        self
    }

    pub const fn stderr(mut self, mode: ProcessStdio) -> Self {
        self.stderr = mode;
        self
    }
}

impl fmt::Debug for ProcessRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProcessRequest")
            .field("program", &self.program)
            .field("args", &self.args)
            .field("current_dir", &self.current_dir)
            .field(
                "environment_keys",
                &self.environment.keys().collect::<Vec<_>>(),
            )
            .field("inherit_environment", &self.inherit_environment)
            .field("stdin", &self.stdin)
            .field("stdout", &self.stdout)
            .field("stderr", &self.stderr)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessExit {
    code: Option<i32>,
    success: bool,
}

impl ProcessExit {
    pub const fn new(code: Option<i32>, success: bool) -> Self {
        Self { code, success }
    }

    pub const fn code(self) -> Option<i32> {
        self.code
    }

    pub const fn success(self) -> bool {
        self.success
    }
}

/// Owned child-process lifecycle. Stream access is ownership-based only; the
/// caller decides whether to read/write directly or adapt onto another runtime.
pub trait ProcessChild: Send {
    type Error: Error + Send + Sync + 'static;

    fn id(&self) -> u32;
    fn take_stdin(&mut self) -> Option<Box<dyn Write + Send>>;
    fn take_stdout(&mut self) -> Option<Box<dyn Read + Send>>;
    fn take_stderr(&mut self) -> Option<Box<dyn Read + Send>>;
    fn try_wait(&mut self) -> Result<Option<ProcessExit>, Self::Error>;
    /// Close stdin still owned by this child and wait for exit.
    /// Transferred stdin is the caller's responsibility; drain piped output
    /// concurrently when it may fill an OS pipe buffer.
    fn wait(&mut self) -> Result<ProcessExit, Self::Error>;
    fn kill(&mut self) -> Result<(), Self::Error>;

    fn close_stdin(&mut self) {
        drop(self.take_stdin());
    }

    fn is_running(&mut self) -> Result<bool, Self::Error> {
        Ok(self.try_wait()?.is_none())
    }
}

/// Process creation returns an owned child.
pub trait ProcessHost: Send + Sync {
    type Error: Error + Send + Sync + 'static;
    type Child: ProcessChild<Error = Self::Error>;

    fn spawn(
        &self,
        authority: &ProcessAuthority,
        request: ProcessRequest,
    ) -> Result<Self::Child, Self::Error>;
}
