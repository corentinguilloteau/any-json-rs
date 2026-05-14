# Contributing to any-json-rs

Thank you for your interest in contributing to any-json-rs! We welcome all forms of contributions, from bug reports and documentation improvements to new features and performance optimizations.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Ways to Contribute](#ways-to-contribute)
- [Getting Started](#getting-started)
- [Reporting Bugs](#reporting-bugs)
- [Proposing Features](#proposing-features)
- [Pull Request Workflow](#pull-request-workflow)
- [Coding Standards](#coding-standards)
- [Testing](#testing)
- [Documentation](#documentation)
- [Commit Message Format](#commit-message-format)
- [MSRV Policy](#msrv-policy)
- [Community](#community)

## Code of Conduct

This project adheres to the [Rust Code of Conduct](https://www.rust-lang.org/policies/code-of-conduct). By participating, you are expected to uphold this code. Please report unacceptable behavior to the maintainers.

## Ways to Contribute

### 1. Report Bugs

Found a bug? Here's how to report it:

1. **Check existing issues** to see if the bug has already been reported
2. **Create a new issue** with:
   - Clear, descriptive title
   - Detailed description of the problem
   - Steps to reproduce
   - Expected behavior vs actual behavior
   - Your environment (Rust version, OS, etc.)
   - Relevant code snippets or error messages

### 2. Suggest Features

Have an idea for improvement? We'd love to hear it:

1. **Search discussions** to see if your idea has been mentioned
2. **Start a discussion** with:
   - Clear use case and motivation
   - Examples of how it would be used
   - Potential implementation approach (optional)

### 3. Improve Documentation

Documentation is crucial! You can:

- Fix typos and clarify confusing sections
- Add examples and tutorials
- Improve API documentation
- Update guides in the `docs/` directory

### 4. Submit Code

Whether it's bug fixes, features, or refactoring:

- Follow the [Pull Request Workflow](#pull-request-workflow)
- Ensure all tests pass
- Include tests for new functionality
- Update documentation as needed

## Getting Started

### Prerequisites

- **Rust**: 1.70 or later (use `rustup` to install)
- **Git**: For cloning and version control

### Development Setup

1. **Clone the repository**:
   ```bash
   git clone https://github.com/corentinguilloteau/any-json-rs.git
   cd any-json-rs
   ```

2. **Build the project**:
   ```bash
   cargo build --workspace
   ```

3. **Run tests**:
   ```bash
   cargo test --workspace
   ```

4. **Run linter**:
   ```bash
   cargo clippy --workspace --all-targets --all-features -- -D warnings
   ```

5. **Format code**:
   ```bash
   cargo fmt --all
   ```

## Reporting Bugs

### Before Creating an Issue

- Check if you're using the latest version
- Try to reproduce the issue in isolation
- Search existing issues to avoid duplicates

### Issue Template

```markdown
**Environment**
- Rust Version: `rustc --version`
- OS: [Windows/Linux/macOS]
- any-json-rs version: 0.1.0

**Description**
Clear description of the issue

**Steps to Reproduce**
1. ...
2. ...

**Expected Behavior**
What should happen

**Actual Behavior**
What actually happens

**Error Message**
Any relevant error output

**Additional Context**
Any other relevant information
```

## Proposing Features

### Before Proposing

- Check the [README](README.md) to see what's already planned
- Search existing discussions to avoid duplicates

### Proposal Template

```markdown
**Use Case**
Why do you need this feature?

**Proposed Solution**
How would you like it to work?

**Alternatives Considered**
Any other approaches?

**Impact**
How would this affect existing users?
```

## Pull Request Workflow

### 1. Create a Branch

```bash
git checkout -b feature/my-feature
# or for bug fixes:
git checkout -b fix/issue-number
```

Branch naming: `feature/*`, `fix/*`, `docs/*`, `refactor/*`

### 2. Make Your Changes

- Follow [Coding Standards](#coding-standards)
- Include tests for new functionality
- Update documentation as needed
- Keep commits logical and well-described

### 3. Run Quality Checks

Before pushing, ensure everything passes:

```bash
# Run all checks
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

### 4. Push and Create PR

```bash
git push origin feature/my-feature
```

Then create a PR on GitHub with:

- **Clear title** describing the change
- **Description** linking to related issues
- **Checklist** confirming you've:
  - [ ] Run `cargo test`
  - [ ] Run `cargo clippy`
  - [ ] Run `cargo fmt`
  - [ ] Updated documentation
  - [ ] Maintained MSRV compatibility
  - [ ] Added tests for new functionality

### 5. Review Process

- Maintainers will review your PR
- Address feedback and requests
- Once approved, your PR will be merged

### PR Template

```markdown
## Description
Brief description of changes

## Related Issues
Fixes #123
Related to #456

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Documentation update
- [ ] Refactoring

## Testing
- [ ] Added unit tests
- [ ] Added integration tests
- [ ] Manual testing completed

## Checklist
- [ ] Code follows style guidelines
- [ ] Self-review completed
- [ ] Comments added for complex logic
- [ ] Documentation updated
- [ ] No new warnings from clippy
- [ ] Tests pass locally
```

## Coding Standards

### General Principles

- **Safety First**: Minimize `unsafe` code; document when necessary
- **Idiomatic Rust**: Follow Rust conventions and best practices
- **Clear Intent**: Write code that's easy to understand
- **Type Safety**: Leverage Rust's type system to prevent errors
- **No Unwrap**: Use proper error handling (`.expect()` with context is acceptable for tests)

### Style Guidelines

- Use `cargo fmt` (enforced in CI)
- Use `cargo clippy` with no warnings (enforced in CI)
- Maximum line width: 100 characters (see `rustfmt.toml`)
- Prefer explicit error handling over panics
- Document public APIs with doc comments

### Code Review Focus

When reviewing code, we check for:

- Correctness and safety
- Performance implications
- API ergonomics
- Test coverage
- Documentation clarity
- Adherence to project conventions

## Testing

### Writing Tests

- **Unit tests**: In the same file, in a `#[cfg(test)]` module
- **Integration tests**: In `tests-integration/src/`
- **Doc tests**: Include runnable examples in doc comments

Example:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parsing_json() {
        let data = b"{}";
        let result = parse(data, Format::Json);
        assert!(result.is_ok());
    }
}
```

### Running Tests

```bash
# All tests
cargo test --workspace

# Specific crate
cargo test -p any-json-core

# Single test
cargo test --package any-json-core test_parsing_json -- --exact

# With output
cargo test --workspace -- --nocapture
```

### Test Coverage

- New features must include tests
- Bug fixes should include regression tests
- Aim for high coverage, but prioritize meaningful tests

## Documentation

### Doc Comments

All public items must have documentation:

```rust
/// Brief description of what this does.
///
/// Longer explanation if needed, explaining why you might use this.
///
/// # Arguments
///
/// * `param1` - Description
/// * `param2` - Description
///
/// # Returns
///
/// Description of the return value
///
/// # Errors
///
/// Describes when and why this function returns an error
///
/// # Examples
///
/// ```
/// use any_json_core::parse;
/// let result = parse(b"test", Format::Json)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn my_function(param1: &str, param2: u32) -> Result<String> {
    todo!()
}
```

### Markdown Guides

- Clear section headers
- Code examples where helpful
- Link to related documentation
- Keep a professional tone

## Commit Message Format

Follow these conventions for commit messages:

```
<module>: <description>

<body>

<footer>
```

### Format Details

- **Module**: Which crate/module this affects (e.g., `core:`, `cli:`, `docs:`)
- **Description**: Imperative mood, no period, present tense (50 chars max)
- **Body**: Explain *why*, not what (wrap at 72 chars), optional
- **Footer**: Issue references (e.g., `Fixes #123`, `Refs #456`)

### Examples

```
core: implement YAML format parser

This adds support for parsing YAML files using the serde_yaml
crate. Includes error handling for invalid YAML syntax.

Fixes #42
```

```
cli: improve error messages for invalid formats
```

```
docs: update architecture guide
```

## MSRV Policy

### Minimum Supported Rust Version

This project supports **Rust 1.70 and later**.

### MSRV Update Policy

- MSRV is updated at most once per quarter
- Updates happen in minor version releases
- MSRV changes are documented in CHANGELOG
- CI tests against both MSRV and latest stable

### How to Test MSRV

```bash
rustup install 1.70
cargo +1.70 build --workspace
cargo +1.70 test --workspace
```

## Community

- **GitHub Issues**: For bugs and feature requests
- **GitHub Discussions**: For general questions and ideas
- **Code Reviews**: Constructive feedback on all PRs
- **Community Standards**: See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)

## Recognition

Contributors are recognized in:
- Git history
- Release notes
- [Contributors section](README.md#authors) (coming soon)

## Questions?

- 📖 Read the [README](README.md)
- 📚 Check the [Docs](docs/)
- 💬 Ask on [GitHub Discussions](https://github.com/corentinguilloteau/any-json-rs/discussions)
- 🐛 Create an [Issue](https://github.com/corentinguilloteau/any-json-rs/issues)

Thank you for contributing! 🚀
