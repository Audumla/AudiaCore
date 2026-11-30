//! Deterministic caller-owned workflow state machines.
//!
//! Workflow owns workflow-local lifecycle, optimistic revision checks, and
//! effects-as-data. It does not publish events, persist snapshots, schedule
//! work, execute effects, own clocks, retry failures, or provide a global
//! workflow runtime.

mod definition;
mod error;
mod instance;

pub use definition::{
    WorkflowDefinition, WorkflowIdError, WorkflowInstanceId, WorkflowStatus, WorkflowTransition,
};
pub use error::WorkflowError;
pub use instance::{WorkflowInstance, WorkflowReceipt, WorkflowSnapshot};
