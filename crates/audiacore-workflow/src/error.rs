use crate::WorkflowStatus;
use audiacore_errors::{CodedError, ErrorCode};

const WORKFLOW_ID_EMPTY: ErrorCode = ErrorCode::new("VAL-WORKFLOW-001");

const WORKFLOW_TERMINAL: ErrorCode = ErrorCode::new("CON-WORKFLOW-001");
const WORKFLOW_REVISION_CONFLICT: ErrorCode = ErrorCode::new("CON-WORKFLOW-002");
const WORKFLOW_DEFINITION_REJECTED: ErrorCode = ErrorCode::new("CON-WORKFLOW-003");
const WORKFLOW_REVISION_EXHAUSTED: ErrorCode = ErrorCode::new("RES-WORKFLOW-001");

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WorkflowError<E> {
    #[error("workflow instance is terminal: {0:?}")]
    Terminal(WorkflowStatus),
    #[error("workflow revision conflict: expected {expected}, actual {actual}")]
    RevisionConflict { expected: u64, actual: u64 },
    #[error("workflow definition rejected transition: {0}")]
    Definition(#[source] E),
    #[error("workflow revision space is exhausted")]
    RevisionExhausted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("workflow instance identifier must not be empty")]
pub struct WorkflowIdError;

impl CodedError for WorkflowIdError {
    fn code(&self) -> ErrorCode {
        WORKFLOW_ID_EMPTY
    }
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
