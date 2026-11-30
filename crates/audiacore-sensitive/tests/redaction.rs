use audiacore_sensitive::*;

#[test]
fn debug_never_exposes_sensitive_value() {
    let secret = Sensitive::new("secret-token".to_owned());
    let debug = format!("{secret:?}");
    assert_eq!(debug, "Sensitive([REDACTED])");
    assert!(!debug.contains("secret-token"));
}

#[test]
fn exposure_and_ownership_transfer_are_explicit() {
    let secret = Sensitive::new(String::from("synthetic-secret"));
    assert_eq!(secret.expose(), "synthetic-secret");
    assert!(!format!("{secret:#?}").contains("synthetic-secret"));
    assert_eq!(secret.into_inner(), "synthetic-secret");
}
