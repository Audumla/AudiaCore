//! Deterministic dotted-path templating over explicitly supplied mappings.
//!
//! Templates resolve `{dotted.path}` placeholders only through nested JSON
//! object mappings supplied by the caller. They never traverse Rust objects,
//! invoke methods, read ambient state, or perform I/O.

mod error;
pub use error::TemplateError;

pub use serde_json::{Map as TemplateContext, Value as TemplateValue};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Literal(String),
    Slot(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    parts: Vec<Part>,
}

impl Template {
    pub fn parse(source: &str) -> Result<Self, TemplateError> {
        let mut parts = Vec::new();
        let mut cursor = 0;

        while let Some(relative_start) = source[cursor..].find(['{', '}']) {
            let start = cursor + relative_start;
            if source.as_bytes()[start] == b'}' {
                return Err(TemplateError::InvalidPlaceholder);
            }
            if start > cursor {
                parts.push(Part::Literal(source[cursor..start].to_owned()));
            }

            let slot_start = start + 1;
            let relative_end = source[slot_start..]
                .find('}')
                .ok_or(TemplateError::UnclosedSlot)?;
            let end = slot_start + relative_end;
            let path = source[slot_start..end].trim();
            if path.is_empty() {
                return Err(TemplateError::EmptySlot);
            }
            if path.split('.').any(|key| {
                key.is_empty()
                    || key
                        .chars()
                        .any(|c| c.is_whitespace() || c == '{' || c == '}')
            }) {
                return Err(TemplateError::InvalidPlaceholder);
            }
            parts.push(Part::Slot(path.to_owned()));
            cursor = end + 1;
        }

        if cursor < source.len() {
            parts.push(Part::Literal(source[cursor..].to_owned()));
        }

        Ok(Self { parts })
    }

    pub fn has_placeholders(&self) -> bool {
        self.parts.iter().any(|part| matches!(part, Part::Slot(_)))
    }

    pub fn render(
        &self,
        context: &TemplateContext<String, TemplateValue>,
    ) -> Result<String, TemplateError> {
        let mut rendered = String::new();
        for part in &self.parts {
            match part {
                Part::Literal(value) => rendered.push_str(value),
                Part::Slot(path) => {
                    let value = resolve_path(context, path)
                        .ok_or_else(|| TemplateError::MissingValue(path.clone()))?;
                    render_value(value, &mut rendered);
                }
            }
        }
        Ok(rendered)
    }
}

fn resolve_path<'a>(
    context: &'a TemplateContext<String, TemplateValue>,
    path: &str,
) -> Option<&'a TemplateValue> {
    let mut segments = path.split('.');
    let first = segments.next()?;
    let mut current = context.get(first)?;

    for segment in segments {
        current = match current {
            TemplateValue::Object(mapping) => mapping.get(segment)?,
            _ => return None,
        };
    }

    Some(current)
}

fn render_value(value: &TemplateValue, rendered: &mut String) {
    match value {
        TemplateValue::Null => {}
        TemplateValue::String(value) => rendered.push_str(value),
        TemplateValue::Bool(_)
        | TemplateValue::Number(_)
        | TemplateValue::Array(_)
        | TemplateValue::Object(_) => rendered.push_str(&value.to_string()),
    }
}
