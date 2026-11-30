use audiacore_errors::ErrorCode;
use audiacore_template::TemplateError;
use std::{error::Error, fmt};

#[derive(Debug)]
pub enum ErrorCatalogueError {
    InvalidYaml {
        source_name: String,
        source: yaml_serde::Error,
    },
    InvalidCode {
        source: String,
        code: String,
    },
    EmptyMessage {
        source: String,
        code: String,
    },
    EmptyResolution {
        source: String,
        code: String,
    },
    InvalidTemplate {
        source: String,
        code: String,
        error: TemplateError,
    },
    DuplicateCode {
        code: String,
        first_source: String,
        second_source: String,
    },
    MissingDefinition {
        code: ErrorCode,
    },
    Render {
        code: ErrorCode,
        source: TemplateError,
    },
}

impl fmt::Display for ErrorCatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidYaml { source_name, .. } => {
                write!(f, "invalid error catalogue YAML from {source_name}")
            }
            Self::InvalidCode { source, code } => {
                write!(f, "invalid error code {code:?} in {source}")
            }
            Self::EmptyMessage { source, code } => {
                write!(f, "empty canonical message for {code} in {source}")
            }
            Self::EmptyResolution { source, code } => {
                write!(f, "empty resolution for {code} in {source}")
            }
            Self::InvalidTemplate { source, code, .. } => {
                write!(f, "invalid message template for {code} in {source}")
            }
            Self::DuplicateCode {
                code,
                first_source,
                second_source,
            } => write!(
                f,
                "duplicate error code {code} in {first_source} and {second_source}"
            ),
            Self::MissingDefinition { code } => {
                write!(
                    f,
                    "no configured definition registered for {}",
                    code.as_str()
                )
            }
            Self::Render { code, .. } => write!(
                f,
                "configured message for {} could not be rendered",
                code.as_str()
            ),
        }
    }
}

impl Error for ErrorCatalogueError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidYaml { source, .. } => Some(source),
            Self::InvalidTemplate { error, .. } | Self::Render { source: error, .. } => Some(error),
            Self::InvalidCode { .. }
            | Self::EmptyMessage { .. }
            | Self::EmptyResolution { .. }
            | Self::DuplicateCode { .. }
            | Self::MissingDefinition { .. } => None,
        }
    }
}
