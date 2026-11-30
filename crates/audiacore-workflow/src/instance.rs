use crate::{
    WorkflowDefinition, WorkflowError, WorkflowInstanceId, WorkflowStatus, WorkflowTransition,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowReceipt<E> {
    revision: u64,
    status: WorkflowStatus,
    effects: Vec<E>,
}

impl<E> WorkflowReceipt<E> {
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub const fn status(&self) -> WorkflowStatus {
        self.status
    }

    pub fn effects(&self) -> &[E] {
        &self.effects
    }

    pub fn into_effects(self) -> Vec<E> {
        self.effects
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowSnapshot<S> {
    id: WorkflowInstanceId,
    revision: u64,
    status: WorkflowStatus,
    state: S,
}

impl<S> WorkflowSnapshot<S> {
    pub fn id(&self) -> &WorkflowInstanceId {
        &self.id
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub const fn status(&self) -> WorkflowStatus {
        self.status
    }

    pub fn state(&self) -> &S {
        &self.state
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowInstance<S> {
    id: WorkflowInstanceId,
    revision: u64,
    status: WorkflowStatus,
    state: S,
}

impl<S> WorkflowInstance<S> {
    pub fn new(id: WorkflowInstanceId, initial_state: S) -> Self {
        Self {
            id,
            revision: 0,
            status: WorkflowStatus::Running,
            state: initial_state,
        }
    }

    pub fn restore(snapshot: WorkflowSnapshot<S>) -> Self {
        Self {
            id: snapshot.id,
            revision: snapshot.revision,
            status: snapshot.status,
            state: snapshot.state,
        }
    }

    pub fn id(&self) -> &WorkflowInstanceId {
        &self.id
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub const fn status(&self) -> WorkflowStatus {
        self.status
    }

    pub fn state(&self) -> &S {
        &self.state
    }

    pub fn snapshot(&self) -> WorkflowSnapshot<S>
    where
        S: Clone,
    {
        WorkflowSnapshot {
            id: self.id.clone(),
            revision: self.revision,
            status: self.status,
            state: self.state.clone(),
        }
    }

    pub fn apply_at<D>(
        &mut self,
        definition: &D,
        expected_revision: u64,
        event: &D::Event,
    ) -> Result<WorkflowReceipt<D::Effect>, WorkflowError<D::Error>>
    where
        D: WorkflowDefinition<State = S>,
    {
        if expected_revision != self.revision {
            return Err(WorkflowError::RevisionConflict {
                expected: expected_revision,
                actual: self.revision,
            });
        }
        if self.status.is_terminal() {
            return Err(WorkflowError::Terminal(self.status));
        }
        let next_revision = self
            .revision
            .checked_add(1)
            .ok_or(WorkflowError::RevisionExhausted)?;

        let transition = definition
            .decide(&self.state, event)
            .map_err(WorkflowError::Definition)?;
        let (state, status, effects) = match transition {
            WorkflowTransition::Continue { state, effects } => {
                (state, WorkflowStatus::Running, effects)
            }
            WorkflowTransition::Complete { state, effects } => {
                (state, WorkflowStatus::Completed, effects)
            }
            WorkflowTransition::Fail { state, effects } => (state, WorkflowStatus::Failed, effects),
        };

        self.state = state;
        self.status = status;
        self.revision = next_revision;

        Ok(WorkflowReceipt {
            revision: self.revision,
            status: self.status,
            effects,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use audiacore_errors::CodedError;
    use std::convert::Infallible;
    struct NeverDecide;
    impl WorkflowDefinition for NeverDecide {
        type State = u8;
        type Event = ();
        type Effect = ();
        type Error = Infallible;
        fn decide(&self, _: &u8, _: &()) -> Result<WorkflowTransition<u8, ()>, Infallible> {
            panic!("revision exhaustion must reject before deciding")
        }
    }
    #[test]
    fn revision_exhaustion_rejects_before_domain_logic_or_mutation() {
        let mut workflow = WorkflowInstance::new(WorkflowInstanceId::new("workflow-1").unwrap(), 0);
        workflow.revision = u64::MAX;
        let error = workflow.apply_at(&NeverDecide, u64::MAX, &()).unwrap_err();
        assert_eq!(error.code().as_str(), "RES-WORKFLOW-001");
        assert_eq!(workflow.revision(), u64::MAX);
        assert_eq!(workflow.state, 0);
    }
}
