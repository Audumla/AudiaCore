use audiacore_errors::{CodedError, ErrorCode};
use std::{error::Error, fmt};

const STALE_PLAN: ErrorCode = ErrorCode::new("CON-MCONTENT-001");
const AUTHORITY_MISMATCH: ErrorCode = ErrorCode::new("CON-MCONTENT-002");
const HOST_OPERATION_FAILED: ErrorCode = ErrorCode::new("IO-MCONTENT-001");

#[derive(Debug)]
pub enum ManagedContentError<E> {
    Host(E),
    StalePlan,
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

impl<E: fmt::Display> fmt::Display for ManagedContentError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Host(error) => write!(f, "Managed Content whole-file host error: {error}"),
            Self::StalePlan => f.write_str("Managed Content observed state has changed"),
            Self::AuthorityMismatch => {
                f.write_str("Managed Content read and write roots must match")
            }
        }
    }
}

impl<E: Error + 'static> Error for ManagedContentError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Host(error) => Some(error),
            Self::StalePlan | Self::AuthorityMismatch => None,
        }
    }
}
