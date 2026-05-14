//! This crate provides a unified interface for validating data against JSON Schemas, supporting multiple input formats.
mod errors;
use errors::Error;
use errors::Result;

use any_json_rs::IntoJSON;

/// Validate instance against schema and get a true if the instance is valid and false otherwise. Draft is detected automatically.
///
/// # Panics
/// This function panics if an invalid schema is passed.
///
/// This function must not be called from within an async runtime if the schema contains external references that require network requests, or it will panic when attempting to block. Run this in a separate blocking thread via `tokio::task::spawn_blocking`.
pub fn is_valid<T: IntoJSON>(schema: &serde_json::Value, instance: &T) -> bool {
    validate(schema, instance).is_ok()
}

/// Validate instance against schema and return the first error if any. Draft is detected automatically.
///
/// # Errors
/// Returns the first `ConversionError` encountered if the instance contains a value that cannot be converted to JSON.
/// Returns the first `ValidationError` encountered when instance violates schema.
///
/// # Panics
/// This function panics if an invalid schema is passed.
///
/// This function must not be called from within an async runtime if the schema contains external references that require network requests, or it will panic when attempting to block. Run this in a separate blocking thread via `tokio::task::spawn_blocking`.
pub fn validate<T: IntoJSON>(schema: &serde_json::Value, instance: &T) -> Result<'static, serde_json::Value> {
    let instance_json = instance.convert().map_err(Error::ConversionError)?;
    jsonschema::validate(schema, &instance_json).map_err(|e| Error::ValidationError(e.to_owned()))?;

    Ok(instance_json)
}
