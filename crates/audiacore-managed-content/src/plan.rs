use audiacore_reconcile::{ReconcileAction, plan as reconcile_presence};
use std::{
    fmt,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedContentTarget {
    path: PathBuf,
}

impl ManagedContentTarget {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct ManagedContentPlan {
    target: ManagedContentTarget,
    action: ReconcileAction<Vec<u8>>,
    pub(super) expected: Option<Vec<u8>>,
}

impl fmt::Debug for ManagedContentPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ManagedContentPlan")
            .field("target", &self.target)
            .finish_non_exhaustive()
    }
}

impl ManagedContentPlan {
    pub fn target(&self) -> &ManagedContentTarget {
        &self.target
    }

    pub fn action(&self) -> &ReconcileAction<Vec<u8>> {
        &self.action
    }
}

pub fn plan(
    target: &ManagedContentTarget,
    observed: &Option<Vec<u8>>,
    desired: &Option<Vec<u8>>,
) -> ManagedContentPlan {
    ManagedContentPlan {
        target: target.clone(),
        action: reconcile_presence(desired.as_ref(), observed.as_ref()),
        expected: observed.clone(),
    }
}
