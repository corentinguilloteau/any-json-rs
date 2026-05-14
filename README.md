# any-json-rs

[![License: MIT/Apache-2.0](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE)
[![Crate](https://img.shields.io/crates/v/any-json-core.svg)](https://crates.io/crates/any-json-core)
[![Docs](https://docs.rs/any-json-core/badge.svg)](https://docs.rs/any-json-core)

Parse anything, validate everywhere.

## What is any-json-rs?

`any-json-rs` is a unified data format conversion and JSON Schema validation toolkit for Rust. It allows you to seamlessly parse multiple data formats (JSON, YAML, TOML, RON, and more) into a common JSON representation, and then validate them against JSON Schema specifications.

This is the Rust implementation of the [any-json npm package](https://npm.im/any-json), designed to be a core component of the **JSON Schema Everywhere Initiative** — enabling validation of any data format using JSON Schema as the universal validation language.

## Design Goals

- **Parse Anything**: Unified interface for multiple data formats
- **Simple & Intuitive**: Easy-to-use API that handles complex conversions
- **Modular**: Use only what you need with granular crate separation
- **Production-Ready**: Comprehensive error handling and type safety
- **Well-Documented**: Extensive docs, examples, and guides

## Quick Start

### Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
any-json-core = "0.1"
```

### Basic Example

```rust
use any_json_core::{parse, Format};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse YAML to JSON
    let yaml_data = b"name: Alice\nage: 30";
    let json_value = parse(yaml_data, Format::Yaml)?;
    
    println!("{}", serde_json::to_string_pretty(&json_value)?);
    Ok(())
}
```

### Using the CLI

```bash
# Parse YAML file to JSON
any-json parse config.yaml

# Validate data against a schema
any-json validate data.toml --schema schema.json
```

## Features

| Feature | Status | Description |
|---------|--------|-------------|
| JSON Parsing | ✅ | Full support via `serde_json` |
| YAML Parsing | ✅ | Full support via `serde_yaml` |
| TOML Parsing | ✅ | Full support via `toml` crate |
| RON Parsing | ✅ | Rusty Object Notation parsing |
| JSON Schema Validation | 🚧 | In development |
| CSV Support | 📋 | Planned |
| Protocol Buffers | 📋 | Planned |
| MessagePack | 📋 | Planned |

## Project Structure

```
any-json-rs/
├── crates/
│   ├── any-json-core/     # Core parsing library
│   ├── any-json-vali/     # Schema validation engine
│   └── any-json-cli/      # Command-line tool
├── examples/              # Usage examples
├── docs/                  # Guides and architecture
└── benches/               # Performance benchmarks
```

### Crates

- **any-json-core**: The main library for parsing multiple formats into JSON values
- **any-json-vali**: JSON Schema validation functionality
- **any-json-cli**: Command-line interface for parsing and validation

## Getting Help

- 📚 [API Documentation](https://docs.rs/any-json-core)
- 📖 [Getting Started Guide](docs/guides/getting-started.md)
- 🏗️ [Architecture Guide](docs/guides/architecture.md)
- 💬 [GitHub Discussions](https://github.com/corentinguilloteau/any-json-rs/discussions)
- 🐛 [Report Issues](https://github.com/corentinguilloteau/any-json-rs/issues)

## Contributing

We welcome contributions from everyone! Here's how you can help:

- **Report Bugs**: [Open an issue](https://github.com/corentinguilloteau/any-json-rs/issues/new)
- **Suggest Features**: [Start a discussion](https://github.com/corentinguilloteau/any-json-rs/discussions/new)
- **Submit Code**: See [CONTRIBUTING.md](CONTRIBUTING.md) for workflow and guidelines
- **Improve Docs**: Documentation improvements are highly valued

## Supported Rust Versions

This project maintains compatibility with **Rust 1.70 and later** using a rolling MSRV policy.

The minimum supported Rust version (MSRV) is updated no more than once per calendar quarter. When updating MSRV, it will be done in a minor version bump.

| Version | Date | Status |
|---------|------|--------|
| 1.70 | 2023-06-01 | Minimum Supported |
| Latest Stable | - | Tested in CI |

## Release Schedule

- **Regular Releases**: Monthly (or as needed)
- **Patch Releases**: Immediately for bug/security fixes
- **LTS Releases**: Announced on a case-by-case basis

For release notes, see the [CHANGELOG](crates/any-json-core/CHANGELOG.md).

## Security

Found a security vulnerability? Please report it privately to the maintainers. See [SECURITY.md](SECURITY.md) for details.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Authors

- Corentin Guilloteau

See [CONTRIBUTING.md](CONTRIBUTING.md) for a list of all contributors.
