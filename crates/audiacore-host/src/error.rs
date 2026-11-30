use audiacore_errors::{CodedError, ErrorCode};
use std::{error::Error, fmt, path::PathBuf};

const PROCESS_PROGRAM_NOT_ABSOLUTE: ErrorCode = ErrorCode::new("VAL-HOST-PROCESS-001");
const PROCESS_CURRENT_DIR_NOT_ABSOLUTE: ErrorCode = ErrorCode::new("VAL-HOST-PROCESS-002");
const PROCESS_ENVIRONMENT_KEY_EMPTY: ErrorCode = ErrorCode::new("VAL-HOST-PROCESS-003");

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
