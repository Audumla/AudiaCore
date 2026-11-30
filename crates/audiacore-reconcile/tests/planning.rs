use audiacore_reconcile::*;

#[test]
fn equal_state_produces_no_effect() {
    assert_eq!(plan(Some(&"same"), Some(&"same")), ReconcileAction::Noop);
}

#[test]
fn presence_planning_distinguishes_create_replace_and_delete() {
    assert_eq!(plan(Some(&"new"), None), ReconcileAction::Create("new"));
    assert_eq!(
        plan(Some(&"new"), Some(&"old")),
        ReconcileAction::Replace("new")
    );
    assert_eq!(plan::<&str>(None, Some(&"old")), ReconcileAction::Delete);
}
