# any-json-rs

Core library for parsing multiple data formats into JSON values.

## Overview

The `any-json-rs` crate provides the foundation for the any- project. It handles parsing of various data formats (JSON, YAML, TOML, RON) and converting them to a unified JSON representation using `serde_json::Value`.

## Acknowlegment

This crate is highly inspired by the [any-json](https://github.com/any-json/any-json) NPM package.

## Features

- **Multiple Format Support**: JSON, YAML, TOML, RON
- **Unified Interface**: All formats parsed to the same JSON value type
- **Type Safety**: Rust's type system ensures format correctness
- **Comprehensive Error Handling**: Clear error messages for format-specific issues
- **Zero-Copy Parsing**: Where possible, efficient parsing without unnecessary copies

## Usage

```rust
use any_json_core::{parse, Format};

let yaml_data = b"name: Alice\nage: 30";
let json_value = parse(yaml_data, Format::Yaml)?;

assert_eq!(json_value["name"], "Alice");
```

## Performance

For benchmarks, run: `cargo bench`

## License

Licensed under MIT license.
