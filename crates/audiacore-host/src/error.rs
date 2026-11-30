use audiacore_errors::{CodedError, ErrorCode};
use std::path::PathBuf;

const PROCESS_PROGRAM_NOT_ABSOLUTE: ErrorCode = ErrorCode::new("VAL-HOST-PROCESS-001");
const PROCESS_CURRENT_DIR_NOT_ABSOLUTE: ErrorCode = ErrorCode::new("VAL-HOST-PROCESS-002");
const PROCESS_ENVIRONMENT_KEY_EMPTY: ErrorCode = ErrorCode::new("VAL-HOST-PROCESS-003");

const FILE_ROOT_NOT_ABSOLUTE: ErrorCode = ErrorCode::new("VAL-HOST-FILE-001");

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FileAuthorityError {
    #[error("file authority root must be absolute: {0:?}")]
    RootNotAbsolute(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProcessContractError {
    #[error("process program path must be absolute: {0:?}")]
    ProgramNotAbsolute(PathBuf),
    #[error("process working directory must be absolute: {0:?}")]
    CurrentDirNotAbsolute(PathBuf),
    #[error("process environment key must not be empty")]
    EmptyEnvironmentKey,
}

impl CodedError for FileAuthorityError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::RootNotAbsolute(_) => FILE_ROOT_NOT_ABSOLUTE,
        }
    }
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
