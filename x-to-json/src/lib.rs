#![warn(missing_docs)]
#![warn(unsafe_code)]
//! Core library for parsing multiple data formats into JSON values.
//!
//! This library provides a unified interface for parsing various data formats
//! and converting them to `serde_json::Value`.
//!
//! Some common formats supported include:
//! - TOML
//! - YAML
//! - JSON5

#![no_std]

extern crate alloc;

use serde_json::Result;
use serde_json::Value;

/// Trait for converting various data formats to JSON values.
/// Implement this trait for each supported data format to enable conversion to `serde_json::Value`.
pub trait IntoJSON {
    /// Convert the implementing type to a `serde_json::Value`.
    ///
    /// # Errors
    /// Returns an error if the conversion fails, such as when encountering unsupported data types or
    /// values that cannot be represented in JSON (e.g., NaN or Infinity in floats).
    fn convert(&self) -> Result<Value>;
}

mod formats;
