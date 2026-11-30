use audiacore_errors::CodedError;
use audiacore_template::*;
use serde_json::json;

fn context(value: TemplateValue) -> TemplateContext<String, TemplateValue> {
    value.as_object().unwrap().clone()
}

#[test]
fn renders_established_single_brace_dotted_mapping_paths() {
    let template =
        Template::parse("Provider {provider.name} resumed {session.provider-session-id}.").unwrap();
    let values = context(json!({
        "provider": {"name": "local"},
        "session": {"provider-session-id": "abc-123"}
    }));

    assert_eq!(
        template.render(&values).unwrap(),
        "Provider local resumed abc-123."
    );
}

#[test]
fn mappings_sequences_scalars_and_null_have_deterministic_text_semantics() {
    let template = Template::parse("{object}|{list}|{count}|{enabled}|{nothing}").unwrap();
    let values = context(json!({
        "object": {"a": 1},
        "list": [1, 2],
        "count": 3,
        "enabled": true,
        "nothing": null
    }));

    assert_eq!(template.render(&values).unwrap(), "{\"a\":1}|[1,2]|3|true|");
}

#[test]
fn parser_and_missing_paths_have_distinct_stable_codes() {
    assert_eq!(
        Template::parse("{}").unwrap_err().code().as_str(),
        "VAL-TEMPLATE-001"
    );
    assert_eq!(
        Template::parse("{name").unwrap_err().code().as_str(),
        "VAL-TEMPLATE-002"
    );

    let template = Template::parse("{profile.name}").unwrap();
    let error = template.render(&TemplateContext::new()).unwrap_err();
    assert_eq!(
        error,
        TemplateError::MissingValue("profile.name".to_owned())
    );
    assert_eq!(error.code().as_str(), "RES-TEMPLATE-001");
}

#[test]
fn non_mapping_intermediate_values_are_not_traversed() {
    let template = Template::parse("{session.id}").unwrap();
    let values = context(json!({"session": "opaque-object"}));

    assert_eq!(
        template.render(&values).unwrap_err(),
        TemplateError::MissingValue("session.id".to_owned())
    );
}

#[test]
fn malformed_dotted_paths_and_unmatched_braces_fail_at_parse_time() {
    for source in [
        "{a..b}", "{.}", "{.name}", "{name.}", "{{name}}", "{a. b}", "{a b}", "text }", "{name} }",
    ] {
        assert_eq!(
            Template::parse(source).unwrap_err().code().as_str(),
            "VAL-TEMPLATE-003",
            "{source}"
        );
    }
    let template = Template::parse("π { session.provider-session-id }").unwrap();
    assert_eq!(
        template
            .render(&context(json!({"session":{"provider-session-id":"ok"}})))
            .unwrap(),
        "π ok"
    );
}
