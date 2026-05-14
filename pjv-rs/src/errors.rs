use std::fmt::Display;

pub type Result<'a, T> = core::result::Result<T, Error<'a>>;

/// Errors that can occur during validation of an instance against a JSON Schema.
#[derive(Debug)]
pub enum Error<'a> {
    /// Represents an error that occurs when a value cannot be converted to JSON.
    ConversionError(serde_json::Error),
    /// Represents an error that occurs when an instance violates the JSON Schema.
    ValidationError(jsonschema::ValidationError<'a>),
}

impl Display for Error<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::ValidationError(msg) => write!(f, "Validation error: {msg}"),
            Error::ConversionError(e) => write!(f, "Conversion error: {e}"),
        }
    }
}
