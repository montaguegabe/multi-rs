# Contributing

Thank you for your interest in contributing to Multi!

## Development Setup

### Prerequisites

- A stable [Rust toolchain](https://rustup.rs/)
- Git

### Clone the Repository

```bash
git clone https://github.com/montaguegabe/multi-rs.git
cd multi-rs
```

The repository is a Cargo workspace: `crates/multi-core` holds the library that the CLI and Multi Desktop share, and `crates/multi-cli` is the `multi` command.

### Verify Setup

```bash
# Run the CLI from source
cargo run -- --help

# Run tests
cargo test
```

Integration tests create temporary git repositories and redirect `~/.multi` to a scratch directory, so they never touch your real registry and need no network.

## Development Workflow

### Running Tests

```bash
# Run all tests
cargo test

# Run the tests of one crate
cargo test -p multi-core

# Run tests matching a pattern
cargo test init
```

### Code Style

The project uses the standard Rust tooling. Both must pass before a change is merged:

```bash
# Lint
cargo clippy --all-targets

# Format code
cargo fmt --all
```

## Making Changes

1. **Create a branch** for your changes:

   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **Make your changes** following the code style guidelines

3. **Add tests** for new functionality

4. **Run the test suite** to ensure everything passes:

   ```bash
   cargo test
   cargo clippy --all-targets
   cargo fmt --all --check
   ```

5. **Commit your changes** with a descriptive message

6. **Push and create a pull request**

## Pull Request Guidelines

- Keep PRs focused on a single feature or fix
- Include tests for new functionality
- Update documentation if needed
- Ensure all tests pass
- Follow the existing code style

## Releases

Every push to `main` publishes the next version to PyPI as `multi-workspace`, tags it and creates a GitHub release; raising `version` in the root `Cargo.toml` sets the next version explicitly. See the comments at the top of `.github/workflows/release.yml`.

## Building Documentation

The documentation in `docs/` is built with [zensical](https://zensical.org/). To preview it locally:

```bash
uvx zensical serve
```

Then open the address it prints in your browser. Pushing changes to `docs/` deploys the site.

## Reporting Issues

Found a bug or have a feature request? Please [open an issue](https://github.com/montaguegabe/multi-rs/issues) on GitHub.

When reporting bugs, please include:

- The output of `multi --version`
- Your operating system
- Steps to reproduce the issue
- Expected vs actual behavior
