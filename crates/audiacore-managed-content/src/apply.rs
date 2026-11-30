use crate::{ManagedContentError, ManagedContentObservation, ManagedContentPlan};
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
    target: &std::path::Path,
) -> Result<ManagedContentObservation, ManagedContentError<H::Error>> {
    let bytes = host
        .read_optional(authority, target)
        .map_err(ManagedContentError::Host)?;
    Ok(ManagedContentObservation {
        root: authority.root().to_owned(),
        target: target.to_owned(),
        bytes,
    })
}

/// Recheck the expected bytes before applying even a no-op. Callers must use
/// the same storage namespace as observation and serialize writers. This is
/// a stale-plan check, not atomic compare-and-swap.
pub fn apply<H: FileHost>(
    host: &H,
    read_authority: &FileReadAuthority,
    authority: &FileWriteAuthority,
    plan: &ManagedContentPlan,
) -> Result<ManagedContentApplyResult, ManagedContentError<H::Error>> {
    if read_authority.root() != plan.observation.root || authority.root() != plan.observation.root {
        return Err(ManagedContentError::AuthorityMismatch);
    }
    if host
        .read_optional(read_authority, plan.target())
        .map_err(ManagedContentError::Host)?
        != plan.observation.bytes
    {
        return Err(ManagedContentError::StalePlan);
    }
    match plan.action() {
        ReconcileAction::Noop => Ok(ManagedContentApplyResult::Noop),
        ReconcileAction::Create(bytes) => {
            host.write(authority, plan.target(), bytes)
                .map_err(ManagedContentError::Host)?;
            Ok(ManagedContentApplyResult::Created)
        }
        ReconcileAction::Replace(bytes) => {
            host.write(authority, plan.target(), bytes)
                .map_err(ManagedContentError::Host)?;
            Ok(ManagedContentApplyResult::Replaced)
        }
        ReconcileAction::Delete => {
            host.remove(authority, plan.target())
                .map_err(ManagedContentError::Host)?;
            Ok(ManagedContentApplyResult::Deleted)
        }
    }
}
