use crate::ConfigLayerId;
use audiacore_errors::{CodedError, ErrorCode};
use std::{error::Error, fmt};

const EMPTY_LAYER_ID: ErrorCode = ErrorCode::new("VAL-CONFIG-001");
const INVALID_LAYER: ErrorCode = ErrorCode::new("CFG-CONFIG-001");
const RESOLUTION_FAILED: ErrorCode = ErrorCode::new("CFG-CONFIG-002");

pub enum ConfigError {
    EmptyLayerId,
    InvalidLayer {
        layer: ConfigLayerId,
        source: toml::de::Error,
    },
    ResolutionFailed {
        source: toml::de::Error,
    },
}

impl fmt::Debug for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Parser diagnostics can contain the original source. Keep them out of
        // default Debug; callers can explicitly inspect Error::source.
        match self {
            Self::EmptyLayerId => f.write_str("EmptyLayerId"),
            Self::InvalidLayer { layer, .. } => f
                .debug_struct("InvalidLayer")
                .field("layer", layer)
                .finish_non_exhaustive(),
            Self::ResolutionFailed { .. } => {
                f.debug_struct("ResolutionFailed").finish_non_exhaustive()
            }
        }
    }
}

impl CodedError for ConfigError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::EmptyLayerId => EMPTY_LAYER_ID,
            Self::InvalidLayer { .. } => INVALID_LAYER,
            Self::ResolutionFailed { .. } => RESOLUTION_FAILED,
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLayerId => f.write_str("configuration layer id must not be empty"),
            Self::InvalidLayer { layer, .. } => {
                write!(f, "configuration layer {layer} is invalid TOML")
            }
            Self::ResolutionFailed { .. } => f.write_str("configuration resolution failed"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::EmptyLayerId => None,
            Self::InvalidLayer { source, .. } | Self::ResolutionFailed { source } => Some(source),
        }
    }
}
