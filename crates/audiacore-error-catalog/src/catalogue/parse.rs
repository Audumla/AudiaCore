use super::ErrorDefinition;
use crate::ErrorCatalogueError;
use audiacore_errors::ErrorCode;
use audiacore_template::Template;
use serde::{
    Deserialize, Deserializer,
    de::{self, MapAccess, Visitor},
};
use std::{collections::BTreeMap, fmt};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDefinition {
    message: String,
    resolution: String,
}

struct RawCatalogue(BTreeMap<String, RawDefinition>);

impl<'de> Deserialize<'de> for RawCatalogue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CatalogueVisitor;

        impl<'de> Visitor<'de> for CatalogueVisitor {
            type Value = RawCatalogue;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a mapping of stable error codes to complete definitions")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut definitions = BTreeMap::new();
                while let Some((code, definition)) = map.next_entry::<String, RawDefinition>()? {
                    if definitions.insert(code.clone(), definition).is_some() {
                        return Err(de::Error::custom(format!(
                            "duplicate error definition for {code}"
                        )));
                    }
                }
                Ok(RawCatalogue(definitions))
            }
        }

        deserializer.deserialize_map(CatalogueVisitor)
    }
}

pub(super) fn parse_layer(
    source: &str,
    yaml: &str,
) -> Result<BTreeMap<String, ErrorDefinition>, ErrorCatalogueError> {
    let RawCatalogue(raw) =
        yaml_serde::from_str(yaml).map_err(|error| ErrorCatalogueError::InvalidYaml {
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
