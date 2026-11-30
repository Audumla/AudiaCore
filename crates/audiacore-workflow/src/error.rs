use crate::WorkflowStatus;
use audiacore_errors::{CodedError, ErrorCode};
use std::{error::Error, fmt};

const WORKFLOW_ID_EMPTY: ErrorCode = ErrorCode::new("VAL-WORKFLOW-001");

const WORKFLOW_TERMINAL: ErrorCode = ErrorCode::new("CON-WORKFLOW-001");
const WORKFLOW_REVISION_CONFLICT: ErrorCode = ErrorCode::new("CON-WORKFLOW-002");
const WORKFLOW_DEFINITION_REJECTED: ErrorCode = ErrorCode::new("CON-WORKFLOW-003");
const WORKFLOW_REVISION_EXHAUSTED: ErrorCode = ErrorCode::new("RES-WORKFLOW-001");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkflowError<E> {
    Terminal(WorkflowStatus),
    RevisionConflict { expected: u64, actual: u64 },
    Definition(E),
    RevisionExhausted,
}

impl<E> CodedError for WorkflowError<E> {
    fn code(&self) -> ErrorCode {
        match self {
            Self::Terminal(_) => WORKFLOW_TERMINAL,
            Self::RevisionConflict { .. } => WORKFLOW_REVISION_CONFLICT,
            Self::Definition(_) => WORKFLOW_DEFINITION_REJECTED,
            Self::RevisionExhausted => WORKFLOW_REVISION_EXHAUSTED,
        }
    }
}

impl<E: fmt::Display> fmt::Display for WorkflowError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Terminal(status) => write!(f, "workflow instance is terminal: {status:?}"),
            Self::RevisionConflict { expected, actual } => write!(
                f,
                "workflow revision conflict: expected {expected}, actual {actual}"
            ),
            Self::Definition(error) => {
                write!(f, "workflow definition rejected transition: {error}")
            }
            Self::RevisionExhausted => f.write_str("workflow revision space is exhausted"),
        }
    }
}

impl<E: Error + 'static> Error for WorkflowError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Definition(error) => Some(error),
            Self::Terminal(_) | Self::RevisionConflict { .. } | Self::RevisionExhausted => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkflowIdError;

impl CodedError for WorkflowIdError {
    fn code(&self) -> ErrorCode {
        WORKFLOW_ID_EMPTY
    }
}

impl fmt::Display for WorkflowIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("workflow instance identifier must not be empty")
    }
}

impl Error for WorkflowIdError {}
