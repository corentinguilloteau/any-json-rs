//! Implements conversion from TOML to JSON.
use alloc::string::String;
use core::fmt::Write;

use serde::de::Error;
use toml::Value as TomlValue;

use crate::Result;
use crate::Value;

impl crate::IntoJSON for TomlValue {
    fn convert(&self) -> Result<Value> {
        match self {
            TomlValue::String(s) => Ok(Value::String(s.clone())),
            TomlValue::Integer(i) => Ok(Value::Number((*i).into())),
            TomlValue::Float(f) => serde_json::Number::from_f64(*f)
                .map(Value::Number)
                .ok_or_else(|| serde_json::Error::custom(format_args!("Invalid float value: {f}"))),
            TomlValue::Boolean(b) => Ok(Value::Bool(*b)),
            TomlValue::Datetime(dt) => convert_datetime(dt),
            TomlValue::Array(arr) => {
                let json_arr = arr.iter().map(Self::convert).collect::<Result<_>>()?;
                Ok(Value::Array(json_arr))
            },
            TomlValue::Table(table) => {
                let json_obj = table
                    .into_iter()
                    .map(|(k, v)| v.convert().map(|json_v| (k.clone(), json_v)))
                    .collect::<Result<_>>()?;
                Ok(Value::Object(json_obj))
            },
        }
    }
}

/// Convertes a TOML datetime (RFC 3339) to a JSON string in ISO 8601 format.
///
/// This conversion can be lossy if the TOML datetime contains components that cannot be represented in JSON (e.g., custom time offsets),
/// in which case an error is returned.
///
/// # Errors
/// Returns an error if the TOML datetime contains components that cannot be represented in JSON (e.g., custom time offsets).
/// This function also returns an error if there is a failure in formatting the date or time components into a string.
fn convert_datetime(dt: &toml::value::Datetime) -> Result<Value> {
    let mut date_string = String::new();

    if let Some(date) = dt.date {
        write!(&mut date_string, "{:04}-{:02}-{:02}", date.year, date.month, date.day)
            .or(Err(serde_json::Error::custom("Failed to write date")))?;
    } else {
        date_string.push_str("0000-00-00");
    }

    date_string.push('T');
    if let Some(time) = dt.time {
        write!(
            &mut date_string,
            "{:02}:{:02}:{:02}.{:03}",
            time.hour,
            time.minute,
            time.second.unwrap_or(0),
            time.nanosecond.unwrap_or(0) / 1_000_000
        )
        .or(Err(serde_json::Error::custom("Failed to write time")))?;
    } else {
        date_string.push_str("00:00:00.000");
    }

    if let Some(offset) = dt.offset {
        match offset {
            toml::value::Offset::Z => date_string.push('Z'),
            toml::value::Offset::Custom { .. } => {
                Err(serde_json::Error::custom(
                    "Custom time offsets are not supported in JSON",
                ))?;
            },
        }
    }

    Ok(Value::String(date_string))
}
