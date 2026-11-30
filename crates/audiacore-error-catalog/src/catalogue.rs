use crate::ErrorCatalogueError;
use audiacore_errors::ErrorCode;
use audiacore_template::{Template, TemplateContext, TemplateValue};
use std::collections::BTreeMap;
mod parse;
use parse::parse_layer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorDefinition {
    message: Template,
    resolution: String,
    source: String,
}

impl ErrorDefinition {
    pub fn resolution(&self) -> &str {
        &self.resolution
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedError {
    code: ErrorCode,
    message: String,
    resolution: String,
}

impl RenderedError {
    pub const fn code(&self) -> ErrorCode {
        self.code
    }

    pub fn category(&self) -> &'static str {
        self.code.category().as_str()
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn resolution(&self) -> &str {
        &self.resolution
    }
}

#[derive(Debug, Default)]
pub struct ErrorCatalogue {
    definitions: BTreeMap<String, ErrorDefinition>,
}

impl ErrorCatalogue {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register one owner-local catalogue layer. Duplicate codes across owners
    /// are rejected rather than silently changing ownership.
    pub fn register_yaml(
        &mut self,
        source: impl Into<String>,
        yaml: &str,
    ) -> Result<(), ErrorCatalogueError> {
        let source = source.into();
        let parsed = parse_layer(&source, yaml)?;

        for code in parsed.keys() {
            if let Some(existing) = self.definitions.get(code) {
                return Err(ErrorCatalogueError::DuplicateCode {
                    code: code.clone(),
                    first_source: existing.source.clone(),
                    second_source: source,
                });
            }
        }

        self.definitions.extend(parsed);
        Ok(())
    }

    /// Explicitly overlay a complete configured definition layer at an
    /// application/configuration edge.
    pub fn overlay_yaml(
        &mut self,
        source: impl Into<String>,
        yaml: &str,
    ) -> Result<(), ErrorCatalogueError> {
        let source = source.into();
        let parsed = parse_layer(&source, yaml)?;
        self.definitions.extend(parsed);
        Ok(())
    }

    pub fn definition(&self, code: ErrorCode) -> Option<&ErrorDefinition> {
        self.definitions.get(code.as_str())
    }

    pub fn render(
        &self,
        code: ErrorCode,
        message_params: &TemplateContext<String, TemplateValue>,
    ) -> Result<RenderedError, ErrorCatalogueError> {
        let definition = self
            .definition(code)
            .ok_or(ErrorCatalogueError::MissingDefinition { code })?;
        let message = definition
            .message
            .render(message_params)
            .map_err(|source| ErrorCatalogueError::Render { code, source })?;

        Ok(RenderedError {
            code,
            message,
            resolution: definition.resolution.clone(),
        })
    }
}
