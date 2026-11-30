use audiacore_errors::*;

struct ExampleError;

impl CodedError for ExampleError {
    fn code(&self) -> ErrorCode {
        ErrorCode::new("CON-ERRORS-001")
    }
}

#[test]
fn coded_errors_expose_identity_not_presentation() {
    let error = ExampleError;
    assert_eq!(error.code().as_str(), "CON-ERRORS-001");
    assert_eq!(error.code().category(), ErrorCategory::Constraint);
    assert_eq!(error.code().category().as_str(), "constraint");
}

#[test]
fn prefix_categories_preserve_original_contract_meaning() {
    assert_eq!(
        ErrorCode::new("RES-EXAMPLE-001").category(),
        ErrorCategory::Resource
    );
    assert_eq!(
        ErrorCode::new("CON-EXAMPLE-001").category(),
        ErrorCategory::Constraint
    );
}

#[test]
fn accepted_code_shape_supports_component_segments() {
    let code = ErrorCode::new("VAL-EXAMPLE-COMPONENT-001");
    assert_eq!(code.as_str(), "VAL-EXAMPLE-COMPONENT-001");
    assert_eq!(code.category(), ErrorCategory::Validation);
}

#[test]
fn dynamic_validation_matches_the_static_constructor_contract() {
    assert!(ErrorCode::is_valid("EXT-GPTAUTO-004"));
    assert!(!ErrorCode::is_valid("VAL-1COMPONENT-001"));
    assert!(!ErrorCode::is_valid("VAL-COMPONENT_-001"));
    assert!(!ErrorCode::is_valid("VAL--001"));
    assert!(!ErrorCode::is_valid("BAD-COMPONENT-001"));
}

#[test]
#[should_panic(expected = "invalid stable error code")]
fn invalid_code_shape_is_rejected() {
    let _ = ErrorCode::new("bad-code");
}

#[test]
fn short_valid_component_and_prefix_are_accepted() {
    assert_eq!(ErrorCode::new("IO-A-001").category(), ErrorCategory::Io);
    assert_eq!(
        ErrorCode::new("TO-A-001").category(),
        ErrorCategory::Timeout
    );
}

#[test]
fn all_valid_prefixes_share_constructor_and_category_rules() {
    for (code, category) in [
        (ErrorCode::new("VAL-A-001"), ErrorCategory::Validation),
        (ErrorCode::new("CON-A-001"), ErrorCategory::Constraint),
        (ErrorCode::new("RES-A-001"), ErrorCategory::Resource),
        (ErrorCode::new("IO-A-001"), ErrorCategory::Io),
        (ErrorCode::new("NET-A-001"), ErrorCategory::Network),
        (ErrorCode::new("TO-A-001"), ErrorCategory::Timeout),
        (ErrorCode::new("EXT-A-001"), ErrorCategory::External),
        (ErrorCode::new("CFG-A-001"), ErrorCategory::Configuration),
        (ErrorCode::new("VER-A-001"), ErrorCategory::Version),
        (ErrorCode::new("INT-A-001"), ErrorCategory::Internal),
        (ErrorCode::new("UNS-A-001"), ErrorCategory::Unsupported),
    ] {
        assert!(ErrorCode::is_valid(code.as_str()));
        assert_eq!(code.category(), category);
    }
}
