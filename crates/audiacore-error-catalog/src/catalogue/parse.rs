use super::ErrorDefinition;
use crate::ErrorCatalogueError;
use audiacore_errors::ErrorCode;
use audiacore_template::Template;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDefinition {
    message: String,
    resolution: String,
}

pub(super) fn parse_layer(
    source: &str,
    yaml: &str,
) -> Result<BTreeMap<String, ErrorDefinition>, ErrorCatalogueError> {
    // Mapping rejects duplicate keys; typed deserialization from Value
    // also rejects non-string scalars rather than coercing them into text.
    let raw: BTreeMap<String, RawDefinition> = yaml_serde::from_str::<yaml_serde::Mapping>(yaml)
        .and_then(|mapping| yaml_serde::from_value(yaml_serde::Value::Mapping(mapping)))
        .map_err(|error| ErrorCatalogueError::InvalidYaml {
            source_name: source.to_owned(),
            source: error,
        })?;

    let mut parsed = BTreeMap::new();
    for (code, raw) in raw {
        if !ErrorCode::is_valid(&code) {
            return Err(ErrorCatalogueError::InvalidCode {
                source: source.to_owned(),
                code,
            });
        }
        if raw.message.trim().is_empty() {
            return Err(ErrorCatalogueError::EmptyMessage {
                source: source.to_owned(),
                code,
            });
        }
        if raw.resolution.trim().is_empty() {
            return Err(ErrorCatalogueError::EmptyResolution {
                source: source.to_owned(),
                code,
            });
        }

        let message = Template::parse(&raw.message).map_err(|error| {
            ErrorCatalogueError::InvalidTemplate {
                source: source.to_owned(),
                code: code.clone(),
                error,
            }
        })?;
        parsed.insert(
            code,
            ErrorDefinition {
                message,
                resolution: raw.resolution,
                source: source.to_owned(),
            },
        );
    }

    Ok(parsed)
}
