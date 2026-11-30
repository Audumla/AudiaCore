use audiacore_errors::{CodedError, ErrorCode};

const STALE_PLAN: ErrorCode = ErrorCode::new("CON-MCONTENT-001");
const AUTHORITY_MISMATCH: ErrorCode = ErrorCode::new("CON-MCONTENT-002");
const HOST_OPERATION_FAILED: ErrorCode = ErrorCode::new("IO-MCONTENT-001");

#[derive(Debug, thiserror::Error)]
pub enum ManagedContentError<E> {
    #[error("Managed Content whole-file host error: {0}")]
    Host(#[source] E),
    #[error("Managed Content observed state has changed")]
    StalePlan,
    #[error("Managed Content read and write roots must match the observed root")]
    AuthorityMismatch,
}

impl<E> CodedError for ManagedContentError<E> {
    fn code(&self) -> ErrorCode {
        match self {
            Self::Host(_) => HOST_OPERATION_FAILED,
            Self::StalePlan => STALE_PLAN,
            Self::AuthorityMismatch => AUTHORITY_MISMATCH,
        }
    }
}
