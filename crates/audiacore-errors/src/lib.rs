//! Stable reusable error identity without presentation ownership.
//!
//! Owning crates keep typed Rust errors and dynamic diagnostic context. This
//! crate owns only stable error-code identity and prefix-derived category.
//! Human-facing message templates, kinds, resolutions and catalogue loading
//! belong to the configured presentation layer above this crate.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCategory {
    Validation,
    Constraint,
    Resource,
    Io,
    Network,
    Timeout,
    External,
    Configuration,
    Version,
    Internal,
    Unsupported,
}

impl ErrorCategory {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Validation => "validation",
            Self::Constraint => "constraint",
            Self::Resource => "resource",
            Self::Io => "io",
            Self::Network => "network",
            Self::Timeout => "timeout",
            Self::External => "external",
            Self::Configuration => "configuration",
            Self::Version => "version",
            Self::Internal => "internal",
            Self::Unsupported => "unsupported",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ErrorCode(&'static str);

impl ErrorCode {
    pub const fn new(code: &'static str) -> Self {
        assert!(Self::is_valid(code), "invalid stable error code");
        Self(code)
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }

    pub const fn is_valid(code: &str) -> bool {
        valid_code(code)
    }

    pub fn category(self) -> ErrorCategory {
        let (prefix, _) = self.0.split_once('-').expect("validated error code");
        prefix_category(prefix.as_bytes()).expect("validated category")
    }
}

pub trait CodedError {
    fn code(&self) -> ErrorCode;
}

const fn valid_code(code: &str) -> bool {
    let bytes = code.as_bytes();
    if bytes.len() < 8 {
        return false;
    }

    let mut first_hyphen = bytes.len();
    let mut last_hyphen = 0;
    let mut index = 0;
    let mut previous_hyphen = false;

    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'-' {
            if index == 0 || previous_hyphen {
                return false;
            }
            if first_hyphen == bytes.len() {
                first_hyphen = index;
            }
            last_hyphen = index;
            previous_hyphen = true;
        } else {
            if !byte.is_ascii_uppercase() && !byte.is_ascii_digit() {
                return false;
            }
            previous_hyphen = false;
        }
        index += 1;
    }

    if previous_hyphen || first_hyphen == bytes.len() || last_hyphen == first_hyphen {
        return false;
    }
    if prefix_category(bytes.split_at(first_hyphen).0).is_none() {
        return false;
    }

    if bytes.len() - last_hyphen - 1 != 3 {
        return false;
    }
    let mut suffix = last_hyphen + 1;
    while suffix < bytes.len() {
        if !bytes[suffix].is_ascii_digit() {
            return false;
        }
        suffix += 1;
    }

    let mut segment_start = first_hyphen + 1;
    if segment_start >= last_hyphen {
        return false;
    }
    index = segment_start;
    while index < last_hyphen {
        if index == segment_start {
            if !bytes[index].is_ascii_uppercase() {
                return false;
            }
        } else if bytes[index] == b'-' {
            segment_start = index + 1;
            if segment_start >= last_hyphen {
                return false;
            }
        } else if !bytes[index].is_ascii_uppercase() && !bytes[index].is_ascii_digit() {
            return false;
        }
        index += 1;
    }

    true
}

const fn prefix_category(prefix: &[u8]) -> Option<ErrorCategory> {
    match prefix {
        b"VAL" => Some(ErrorCategory::Validation),
        b"CON" => Some(ErrorCategory::Constraint),
        b"RES" => Some(ErrorCategory::Resource),
        b"IO" => Some(ErrorCategory::Io),
        b"NET" => Some(ErrorCategory::Network),
        b"TO" => Some(ErrorCategory::Timeout),
        b"EXT" => Some(ErrorCategory::External),
        b"CFG" => Some(ErrorCategory::Configuration),
        b"VER" => Some(ErrorCategory::Version),
        b"INT" => Some(ErrorCategory::Internal),
        b"UNS" => Some(ErrorCategory::Unsupported),
        _ => None,
    }
}
