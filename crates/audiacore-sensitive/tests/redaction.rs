use audiacore_errors::CodedError;
use audiacore_sensitive::*;

#[test]
fn debug_never_exposes_sensitive_value() {
    let secret = Sensitive::new("secret-token".to_owned());
    let debug = format!("{secret:?}");
    assert_eq!(debug, "Sensitive([REDACTED])");
    assert!(!debug.contains("secret-token"));
}

#[test]
fn redaction_is_explicit_and_deterministic() {
    let values = [
        Sensitive::new("alpha".to_owned()),
        Sensitive::new("beta".to_owned()),
    ];
    assert_eq!(
        redact_text("alpha then beta then alpha".to_owned(), &values),
        "[REDACTED] then [REDACTED] then [REDACTED]"
    );
}

#[test]
fn key_validation_has_stable_error_identity() {
    let error = SensitiveKey::new(" ").unwrap_err();
    assert_eq!(error.code().as_str(), "VAL-SENSITIVE-001");
}
