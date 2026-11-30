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
