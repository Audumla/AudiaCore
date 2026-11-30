use audiacore_error_catalog::*;
use audiacore_errors::ErrorCode;
use audiacore_template::{TemplateContext, TemplateValue};
use std::error::Error;

const BASE: &str = r#"
CON-EXAMPLE-002:
  message: "Object '{object.id}' changed from revision {expected} to {actual}."
  resolution: "Reload the latest state and retry."
"#;

fn params() -> TemplateContext<String, TemplateValue> {
    let mut object = TemplateContext::new();
    object.insert("id".to_owned(), TemplateValue::String("obj-7".to_owned()));
    let mut params = TemplateContext::new();
    params.insert("object".to_owned(), TemplateValue::Object(object));
    params.insert("expected".to_owned(), TemplateValue::from(3));
    params.insert("actual".to_owned(), TemplateValue::from(4));
    params
}

#[test]
fn code_owns_category_and_catalogue_owns_presentation() {
    let mut catalogue = ErrorCatalogue::new();
    catalogue
        .register_yaml("example/errors.yaml", BASE)
        .unwrap();

    let rendered = catalogue
        .render(ErrorCode::new("CON-EXAMPLE-002"), &params())
        .unwrap();

    assert_eq!(rendered.category(), "constraint");
    assert_eq!(
        rendered.message(),
        "Object 'obj-7' changed from revision 3 to 4."
    );
    assert_eq!(rendered.resolution(), "Reload the latest state and retry.");
    assert_eq!(
        catalogue
            .definition(ErrorCode::new("CON-EXAMPLE-002"))
            .unwrap()
            .source(),
        "example/errors.yaml"
    );
}

#[test]
fn missing_required_params_fail_without_ambient_state() {
    let mut catalogue = ErrorCatalogue::new();
    catalogue
        .register_yaml("example/errors.yaml", BASE)
        .unwrap();
    let error = catalogue
        .render(ErrorCode::new("CON-EXAMPLE-002"), &TemplateContext::new())
        .unwrap_err();

    assert!(matches!(error, ErrorCatalogueError::Render { .. }));
    assert_eq!(
        error.source().unwrap().to_string(),
        "missing template value: object.id"
    );
}

#[test]
fn duplicate_codes_inside_or_across_sources_are_rejected() {
    let duplicate = r#"
VAL-THING-001:
  message: "one"
  resolution: "fix one"
VAL-THING-001:
  message: "two"
  resolution: "fix two"
"#;
    assert!(matches!(
        ErrorCatalogue::new()
            .register_yaml("thing/errors.yaml", duplicate)
            .unwrap_err(),
        ErrorCatalogueError::InvalidYaml { .. }
    ));

    let mut catalogue = ErrorCatalogue::new();
    catalogue.register_yaml("first/errors.yaml", BASE).unwrap();
    assert!(matches!(
        catalogue
            .register_yaml("second/errors.yaml", BASE)
            .unwrap_err(),
        ErrorCatalogueError::DuplicateCode { .. }
    ));
}

#[test]
fn explicit_overlay_replaces_complete_definition() {
    let mut catalogue = ErrorCatalogue::new();
    catalogue
        .register_yaml("example/errors.yaml", BASE)
        .unwrap();
    catalogue
        .overlay_yaml(
            "project/errors.yaml",
            r#"
CON-EXAMPLE-002:
  message: "Revision {actual} superseded {expected}."
  resolution: "Refresh before retrying."
"#,
        )
        .unwrap();

    let rendered = catalogue
        .render(ErrorCode::new("CON-EXAMPLE-002"), &params())
        .unwrap();
    assert_eq!(rendered.message(), "Revision 4 superseded 3.");
    assert_eq!(rendered.resolution(), "Refresh before retrying.");
    assert_eq!(
        catalogue
            .definition(ErrorCode::new("CON-EXAMPLE-002"))
            .unwrap()
            .source(),
        "project/errors.yaml"
    );
}

#[test]
fn legacy_kind_and_malformed_definitions_fail_before_registration() {
    let legacy_kind = r#"
VAL-THING-001:
  kind: validation
  message: "bad"
  resolution: "fix"
"#;
    assert!(matches!(
        ErrorCatalogue::new()
            .register_yaml("legacy-kind", legacy_kind)
            .unwrap_err(),
        ErrorCatalogueError::InvalidYaml { .. }
    ));

    let invalid_code = r#"
BAD-THING-001:
  message: "bad"
  resolution: "fix"
"#;
    assert!(matches!(
        ErrorCatalogue::new()
            .register_yaml("bad-code", invalid_code)
            .unwrap_err(),
        ErrorCatalogueError::InvalidCode { .. }
    ));
}

#[test]
fn malformed_placeholder_rejects_entire_catalogue_layer() {
    let mut catalogue = ErrorCatalogue::new();
    catalogue.register_yaml("existing", BASE).unwrap();
    let malformed = r#"
VAL-TEST-001:
  message: "Valid message"
  resolution: "Fix it"
VAL-TEST-002:
  message: "Invalid {a..b}"
  resolution: "Fix it"
"#;
    assert!(matches!(
        catalogue.register_yaml("bad", malformed),
        Err(ErrorCatalogueError::InvalidTemplate { .. })
    ));
    assert!(
        catalogue
            .definition(ErrorCode::new("VAL-TEST-001"))
            .is_none()
    );
    assert!(
        catalogue
            .definition(ErrorCode::new("CON-EXAMPLE-002"))
            .is_some()
    );
}

#[test]
fn library_mapping_enforces_unique_keys_and_string_fields() {
    for yaml in [
        "VAL-THING-001: {message: first, message: second, resolution: fix}",
        "VAL-THING-001: {message: 123, resolution: fix}",
        "VAL-THING-001: {message: true, resolution: fix}",
        "VAL-THING-001: {message: text, resolution: false}",
        "1: {message: text, resolution: fix}",
        "[]",
    ] {
        let mut catalogue = ErrorCatalogue::new();
        catalogue.register_yaml("existing", BASE).unwrap();
        assert!(
            matches!(
                catalogue.register_yaml("invalid", yaml),
                Err(ErrorCatalogueError::InvalidYaml { .. })
            ),
            "{yaml}"
        );
        assert!(
            catalogue
                .definition(ErrorCode::new("CON-EXAMPLE-002"))
                .is_some()
        );
        assert!(
            catalogue
                .definition(ErrorCode::new("VAL-THING-001"))
                .is_none()
        );
    }
    let mut catalogue = ErrorCatalogue::new();
    catalogue
        .register_yaml(
            "quoted",
            r#"VAL-THING-001: {message: "123", resolution: "true"}"#,
        )
        .unwrap();
    let rendered = catalogue
        .render(ErrorCode::new("VAL-THING-001"), &TemplateContext::new())
        .unwrap();
    assert_eq!(rendered.message(), "123");
    assert_eq!(rendered.resolution(), "true");
}
