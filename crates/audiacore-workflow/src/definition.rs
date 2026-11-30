use audiacore_errors::{CodedError, ErrorCode};
use std::{error::Error, fmt};

const WORKFLOW_ID_EMPTY: ErrorCode = ErrorCode::new("VAL-WORKFLOW-001");

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkflowInstanceId(String);

impl WorkflowInstanceId {
    pub fn new(value: impl Into<String>) -> Result<Self, WorkflowIdError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(WorkflowIdError);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for WorkflowInstanceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkflowStatus {
    Running,
    Completed,
    Failed,
}

impl WorkflowStatus {
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkflowTransition<S, E> {
    Continue { state: S, effects: Vec<E> },
    Complete { state: S, effects: Vec<E> },
    Fail { state: S, effects: Vec<E> },
}

pub trait WorkflowDefinition {
    type State;
    type Event;
    type Effect;
    type Error;

    fn decide(
        &self,
        state: &Self::State,
        event: &Self::Event,
    ) -> Result<WorkflowTransition<Self::State, Self::Effect>, Self::Error>;
}
