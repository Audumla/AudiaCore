use audiacore_config::*;
use audiacore_errors::CodedError;
use toml::Table;

#[test]
fn default_diagnostics_do_not_render_configuration_values() {
    let secret = "synthetic-private-token";
    let source = format!("token = \"{secret}\"");
    let layers = ConfigLayers::new()
        .merge_toml(ConfigLayerId::new("test").unwrap(), &source)
        .unwrap();
    assert!(!format!("{layers:?}").contains(secret));
    let resolved = layers.resolve::<Table>().unwrap();
    assert!(!format!("{resolved:?}").contains(secret));
    let invalid = format!("token = \"{secret}");
    let error = ConfigLayers::new()
        .merge_toml(ConfigLayerId::new("test").unwrap(), &invalid)
        .unwrap_err();
    assert!(!format!("{error:?} {error}").contains(secret));
    let error = ConfigLayers::new()
        .merge_toml(ConfigLayerId::new("test").unwrap(), &source)
        .unwrap()
        .resolve::<u32>()
        .unwrap_err();
    assert!(!format!("{error:?} {error}").contains(secret));
}
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq, Eq)]
struct TestConfig {
    events: EventConfig,
    nested: NestedConfig,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
struct EventConfig {
    retention: usize,
    mode: String,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
struct NestedConfig {
    left: u32,
    right: u32,
}

fn layer(id: &str) -> ConfigLayerId {
    ConfigLayerId::new(id).unwrap()
}

#[test]
fn default_and_new_resolve_empty_layers_equally() {
    assert_eq!(
        ConfigLayers::default().resolve::<Table>().unwrap(),
        ConfigLayers::new().resolve::<Table>().unwrap()
    );
}

#[test]
fn ordered_layers_recursively_override_without_external_sources() {
    let resolved = ConfigLayers::new()
        .merge_toml(
            layer("defaults"),
            r#"
                [events]
                retention = 8
                mode = "durable"
                [nested]
                left = 1
                right = 2
            "#,
        )
        .unwrap()
        .merge_toml(
            layer("project"),
            r#"
                [events]
                retention = 4
                [nested]
                right = 9
            "#,
        )
        .unwrap()
        .resolve::<TestConfig>()
        .unwrap();

    assert_eq!(resolved.value().events.retention, 4);
    assert_eq!(resolved.value().events.mode, "durable");
    assert_eq!(resolved.value().nested.left, 1);
    assert_eq!(resolved.value().nested.right, 9);
    assert_eq!(
        resolved
            .layers()
            .iter()
            .map(ConfigLayerId::as_str)
            .collect::<Vec<_>>(),
        vec!["defaults", "project"]
    );
}

#[test]
fn layer_order_changes_effective_value_and_provenance() {
    #[derive(Debug, Deserialize)]
    struct ValueConfig {
        value: u32,
    }

    let first = ConfigLayers::new()
        .merge_toml(layer("one"), "value = 1")
        .unwrap()
        .merge_toml(layer("two"), "value = 2")
        .unwrap()
        .resolve::<ValueConfig>()
        .unwrap();
    let reversed = ConfigLayers::new()
        .merge_toml(layer("two"), "value = 2")
        .unwrap()
        .merge_toml(layer("one"), "value = 1")
        .unwrap()
        .resolve::<ValueConfig>()
        .unwrap();

    assert_eq!(first.value().value, 2);
    assert_eq!(reversed.value().value, 1);
    assert_eq!(first.layers(), &[layer("one"), layer("two")]);
    assert_eq!(reversed.layers(), &[layer("two"), layer("one")]);
}

#[test]
fn invalid_layer_and_resolution_have_distinct_stable_codes() {
    let parse = ConfigLayers::new()
        .merge_toml(layer("broken"), "[not closed")
        .unwrap_err();
    assert_eq!(parse.code().as_str(), "CFG-CONFIG-001");

    let resolution = ConfigLayers::new()
        .merge_toml(layer("wrong-type"), "value = true")
        .unwrap()
        .resolve::<u32>()
        .unwrap_err();
    assert_eq!(resolution.code().as_str(), "CFG-CONFIG-002");
}

#[test]
fn empty_layer_id_is_rejected_with_stable_identity() {
    let error = ConfigLayerId::new(" ").unwrap_err();
    assert_eq!(error.code().as_str(), "VAL-CONFIG-001");
}

#[test]
fn toml_1_1_and_strict_typed_resolution_are_preserved() {
    #[derive(Debug, Deserialize)]
    struct Settings {
        port: u32,
    }
    let settings = ConfigLayers::new()
        .merge_toml(layer("valid"), "port = 42")
        .unwrap()
        .resolve::<Settings>()
        .unwrap();
    assert_eq!(settings.value().port, 42);
    for source in ["port = '42'", "port = true", "port = 4.2"] {
        let error = ConfigLayers::new()
            .merge_toml(layer("invalid type"), source)
            .unwrap()
            .resolve::<Settings>()
            .unwrap_err();
        assert_eq!(error.code().as_str(), "CFG-CONFIG-002");
    }
    let table = ConfigLayers::new()
        .merge_toml(layer("toml 1.1"), "a = {\n  x = 1,\n  y = 2,\n}")
        .unwrap()
        .resolve::<Table>()
        .unwrap();
    assert_eq!(table.value()["a"]["y"].as_integer(), Some(2));
}
