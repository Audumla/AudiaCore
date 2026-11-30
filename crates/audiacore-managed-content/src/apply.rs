use crate::{ManagedContentError, ManagedContentPlan, ManagedContentTarget};
use audiacore_host::{FileHost, FileReadAuthority, FileWriteAuthority};
use audiacore_reconcile::ReconcileAction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagedContentApplyResult {
    Noop,
    Created,
    Replaced,
    Deleted,
}

pub fn observe<H: FileHost>(
    host: &H,
    authority: &FileReadAuthority,
    target: &ManagedContentTarget,
) -> Result<Option<Vec<u8>>, ManagedContentError<H::Error>> {
    host.read_optional(authority, target.path())
        .map_err(ManagedContentError::Host)
}

/// Recheck the expected bytes before applying even a no-op. This is a
/// stale-plan check, not atomic compare-and-swap; callers must serialize writers.
pub fn apply<H: FileHost>(
    host: &H,
    read_authority: &FileReadAuthority,
    authority: &FileWriteAuthority,
    plan: &ManagedContentPlan,
) -> Result<ManagedContentApplyResult, ManagedContentError<H::Error>> {
    if read_authority.root() != authority.root() {
        return Err(ManagedContentError::AuthorityMismatch);
    }
    if observe(host, read_authority, plan.target())? != plan.expected {
        return Err(ManagedContentError::StalePlan);
    }
    match plan.action() {
        ReconcileAction::Noop => Ok(ManagedContentApplyResult::Noop),
        ReconcileAction::Create(bytes) => {
            host.write(authority, plan.target().path(), bytes)
                .map_err(ManagedContentError::Host)?;
            Ok(ManagedContentApplyResult::Created)
        }
        ReconcileAction::Replace(bytes) => {
            host.write(authority, plan.target().path(), bytes)
                .map_err(ManagedContentError::Host)?;
            Ok(ManagedContentApplyResult::Replaced)
        }
        ReconcileAction::Delete => {
            host.remove(authority, plan.target().path())
                .map_err(ManagedContentError::Host)?;
            Ok(ManagedContentApplyResult::Deleted)
        }
    }
}
