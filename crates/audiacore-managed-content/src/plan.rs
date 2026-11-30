use audiacore_reconcile::{ReconcileAction, plan as reconcile_presence};
use std::{
    fmt,
    path::{Path, PathBuf},
};

/// An observation binds contents to the requested path and authority root.
/// Only the observation operation constructs this value.
#[derive(Clone, PartialEq, Eq)]
pub struct ManagedContentObservation {
    pub(super) root: PathBuf,
    pub(super) target: PathBuf,
    pub(super) bytes: Option<Vec<u8>>,
}

impl fmt::Debug for ManagedContentObservation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ManagedContentObservation")
            .field("root", &self.root)
            .field("target", &self.target)
            .finish_non_exhaustive()
    }
}

impl ManagedContentObservation {
    pub fn contents(&self) -> Option<&[u8]> {
        self.bytes.as_deref()
    }

    pub fn target(&self) -> &Path {
        &self.target
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct ManagedContentPlan {
    pub(super) observation: ManagedContentObservation,
    action: ReconcileAction<Vec<u8>>,
}

impl fmt::Debug for ManagedContentPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ManagedContentPlan")
            .field("observation", &self.observation)
            .finish_non_exhaustive()
    }
}

impl ManagedContentPlan {
    pub fn target(&self) -> &Path {
        self.observation.target()
    }

    pub fn action(&self) -> &ReconcileAction<Vec<u8>> {
        &self.action
    }
}

/// Consume the observation so the target cannot be independently substituted.
pub fn plan(
    observation: ManagedContentObservation,
    desired: &Option<Vec<u8>>,
) -> ManagedContentPlan {
    let action = reconcile_presence(desired.as_ref(), observation.bytes.as_ref());
    ManagedContentPlan {
        observation,
        action,
    }
}
