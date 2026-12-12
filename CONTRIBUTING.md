# Contributing to UBUNDENT

!!!Thank you for your interest in contributing to UBUNDENT!!! This guide will help you get started.

## Table of Contents

1. [Code of Conduct](#code-of-conduct)
2. [Getting Started](#getting-started)
3. [Development Environment](#development-environment)
4. [Code Standards](#code-standards)
5. [Testing](#testing)
6. [Commit Conventions](#commit-conventions)
7. [Branch Conventions](#branch-conventions)
8. [Pull Request Process](#pull-request-process)
9. [Review Expectations](#review-expectations)
10. [Architecture Decisions](#architecture-decisions)

---

## Code of Conduct

This project follows the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md). By participating, you agree to uphold this code.

---

## Getting Started

### Prerequisites

- **Rust 1.99+** (stable) — managed via `rust-toolchain.toml`
- **Linux** — UBUNDENT is Linux-native (kernel 5.10+)
- **Git** — for version control
- **SQLite development libraries** — `libsqlite3-dev` (Debian/Ubuntu), `sqlite-devel` (Fedora), `sqlite` (Arch)

### Clone and Build

```bash
git clone https://github.com/ubundent/ubundent.git
cd ubundent

# Verify toolchain
rustup show

# Build everything
cargo build --workspace --all-features

# Run tests
cargo test --workspace

# Run checks
cargo fmt --check
cargo clippy --workspace --all-targets --all-features
cargo check --workspace --all-targets --all-features
```

### Useful Development Tools

```bash
# Install optional but recommended tools
cargo install cargo-nextest      # Faster test runner
cargo install cargo-audit        # Security auditing
cargo install cargo-deny         # Dependency policy
cargo install cargo-outdated     # Check for updates
cargo install cargo-tree         # Dependency visualization
```

---

## Development Environment

### IDE Setup

**VS Code** (recommended):
- Install `rust-analyzer` extension
- Enable `rust-analyzer.checkOnSave` = true
- Enable `rust-analyzer.cargo.allFeatures` = true
- Install `Even Better TOML` for config files

**Neovim**:
- Use `nvim-lspconfig` with `rust_analyzer`
- Install `rust-tools.nvim` for enhanced features

**CLion/IntelliJ**:
- Install Rust plugin
- Enable all features in Cargo settings

### Environment Variables

```bash
# Optional: override config location
export UBUNDENT_CONFIG=/path/to/config.toml

# Optional: set log level for development
export RUST_LOG=debug

# Optional: disable color in CI
export NO_COLOR=1
```

### Database Location

Development databases are stored in:
- `~/.local/share/ubundent/ubundent.db` (default)
- Or `target/debug/ubundent.db` when running from build directory

---

## Code Standards

### Rust Style

- **Formatting**: `rustfmt` with project config (`rustfmt.toml`)
- **Linting**: `clippy` with project config (`clippy.toml`, `Cargo.toml`)
- **Edition**: 2021
- **MSRV**: Latest stable Rust (updated regularly)

### Code Organization

- **Small, focused functions** — Prefer many small functions over few large ones
- **Explicit over implicit** — Avoid hidden magic; make control flow obvious
- **Error handling** — Use `thiserror` for library errors, `anyhow` for application errors
- **No `unwrap()`/`expect()` in production** — Unless invariant is documented
- **Documentation** — Public APIs must have rustdoc comments explaining *why*, not just *what*

### Module Structure

```
crates/ubundent-<name>/
├── src/
│   ├── lib.rs          # Public API re-exports
│   ├── error.rs        # Error types (thiserror)
│   ├── types.rs        # Core domain types
│   ├── <domain>.rs     # Domain-specific modules
│   └── tests/          # Unit tests (inline or separate files)
├── tests/              # Integration tests
├── benches/            # Benchmarks (Criterion)
└── Cargo.toml
```

### Naming Conventions

| Item | Convention |
|------|------------|
| Crates | `kebab-case` (`ubundent-core`) |
| Modules | `snake_case` |
| Types | `PascalCase` |
| Functions | `snake_case` |
| Constants | `SCREAMING_SNAKE_CASE` |
| Macros | `snake_case!` |
| Features | `kebab-case` |

### Error Handling

```rust
// Library errors — use thiserror
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("database connection failed: {0}")]
    Connection(#[from] rusqlite::Error),
    #[error("migration {version} failed: {source}")]
    Migration { version: u32, source: rusqlite::Error },
}

// Application errors — use anyhow
fn run_investigation() -> anyhow::Result<Investigation> {
    let db = Database::open(path).context("failed to open database")?;
    // ...
}
```

### Async Guidelines

- Use `tokio` only where async provides measurable advantage
- Prefer synchronous APIs for CPU-bound work
- Avoid `async` in public trait definitions unless necessary
- Use `tokio::task::spawn_blocking` for blocking operations

### Unsafe Code

- **Minimize unsafe** — Only when absolutely necessary
- **Document every unsafe block** — Explain why it's safe
- **Use `#![deny(unsafe_code)]`** where possible
- **Prefer safe abstractions** — `std`, `parking_lot`, `crossbeam`

---

## Testing

Testing is mandatory, not optional. Every feature must have tests.

### Test Layers

| Layer | Location | Purpose |
|-------|----------|---------|
| Unit | `src/**/*.rs` (inline `#[cfg(test)]`) | Test individual functions/types |
| Integration | `tests/integration/` | Test cross-crate workflows |
| Property | `tests/integration/` with `proptest` | Test invariants with generated inputs |
| Scenario | `tests/scenarios/` | End-to-end test scenarios |
| Benchmarks | `benches/` | Performance regression detection |

### Running Tests

```bash
# All tests
cargo test --workspace --all-features

# Specific crate
cargo test -p ubundent-core --all-features

# Integration tests only
cargo test --test integration --all-features

# With nextest (recommended)
cargo nextest run --workspace --all-features

# Single test
cargo test -p ubundent-core test_process_identity -- --nocapture
```

### Test Requirements

- **Deterministic** — No flaky tests; same input = same output
- **Fast** — Unit tests < 100ms each; integration tests < 5s each
- **Isolated** — No shared mutable state between tests
- **Descriptive names** — `test_<what>_<expected_behavior>`
- **Edge cases** — Test PID reuse, permission denied, clock changes, etc.

### Causal Analysis Tests

Every causal-analysis test **must** verify:
- Engine does NOT infer causation from temporal proximity alone
- Hypotheses include supporting AND contradicting evidence
- Confidence classifications are justified by evidence
- Results are reproducible across runs

---

## Commit Conventions

We use [Conventional Commits](https://www.conventionalcommits.org/).

### Format

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Types

| Type | Description |
|------|-------------|
| `feat` | New feature |
| `fix` | Bug fix |
| `perf` | Performance improvement |
| `refactor` | Code restructuring (no behavior change) |
| `docs` | Documentation only |
| `test` | Test additions/changes |
| `chore` | Maintenance (deps, CI, tooling) |
| `build` | Build system changes |
| `ci` | CI/CD changes |
| `security` | Security fixes |

### Scopes

Use crate name or subsystem: `core`, `collector`, `storage`, `graph`, `analysis`, `cli`, `tui`, `migrations`, `tests`, `docs`, `ci`, `deps`

### Examples

```
feat(collector): add process lifecycle observation

Implements ProcessStarted, ProcessExited, and ProcessDisappeared
events with composite process identity (PID + start_time + boot_id).

Closes #42
```

```
fix(storage): prevent duplicate event insertion

Added unique constraint on (investigation_id, event_id) and
handled constraint violation in repository layer.

Fixes #156
```

```
perf(graph): optimize investigation traversal

Replaced recursive DFS with iterative approach using smallvec
for stack allocation. Reduces allocation by ~40% for deep graphs.
```

```
docs(architecture): document event provenance model

Added section explaining observation vs inference distinction
and how provenance tracks through analysis pipeline.
```

### Rules

- **Subject line**: Imperative mood, lowercase, no period, ≤ 72 chars
- **Body**: Explain *what* and *why*, not *how* (code shows how)
- **Footer**: Reference issues (`Fixes #123`, `Closes #456`)
- **One logical change per commit** — Split large changes
- **No WIP commits in main history** — Squash before merge

---

## Branch Conventions

| Branch Pattern | Purpose |
|----------------|---------|
| `main` | Stable, release-ready code |
| `feature/<name>` | New features |
| `fix/<name>` | Bug fixes |
| `docs/<name>` | Documentation updates |
| `refactor/<name>` | Refactoring |
| `perf/<name>` | Performance improvements |
| `security/<name>` | Security fixes |
| `release/<version>` | Release preparation |

### Rules

- **Never commit directly to `main`** — Use PRs
- **Branch from `main`** — Keep up to date with `main`
- **Delete merged branches** — Clean up after PR merge
- **Descriptive names** — `feature/causal-hypothesis-engine`, not `feature/new-stuff`

---

## Pull Request Process

### Before Opening a PR

1. **Run all checks locally**:
   ```bash
   make check      # fmt + clippy + check
   make test       # All tests pass
   make audit      # Security audit clean
   ```

2. **Update documentation** — If user-facing changes

3. **Update CHANGELOG.md** — For user-facing changes (under `## Unreleased`)

4. **Write clear commit messages** — Follow conventions

### PR Requirements

| Requirement | Description |
|-------------|-------------|
| Clear title | Conventional Commit format |
| Description | What, why, how (brief) |
| Linked issue | `Fixes #123` or `Relates to #456` |
| Tests | New tests for new functionality |
| Docs | Updated for user-facing changes |
| No warnings | Clean compile, clippy, fmt |
| CI passes | All GitHub Actions green |

### PR Template

Use the [PR template](.github/PULL_REQUEST_TEMPLATE.md) — it will auto-populate.

### Review Process

1. **Automated checks** — CI must pass
2. **Code review** — At least one maintainer approval
3. **Test verification** — Reviewer runs tests if needed
4. **Merge** — Squash and merge to `main`

### Review Expectations

- **Be respectful** — Constructive feedback only
- **Explain reasoning** — Why a change is needed
- **Suggest alternatives** — Don't just say "this is wrong"
- **Approve when ready** — Don't hold up trivial nits
- **Ask questions** — If something is unclear

---

## Architecture Decisions

Major architectural decisions are documented in [Architecture Decision Records](docs/adr/). When proposing significant changes:

1. **Check existing ADRs** — Don't re-litigate settled decisions
2. **Propose new ADR** — For changes affecting multiple crates
3. **Discuss in issue first** — Before implementing

### Key Architectural Principles

| Principle | Application |
|-----------|-------------|
| Correctness over speed | Never sacrifice correctness for performance |
| Explicit over implicit | No hidden behavior; make it visible |
| Deterministic | Same input → same output, always |
| Local-first | No network required for core functionality |
| Evidence-driven | Distinguish observation from inference |
| Privacy-conscious | Minimize data collection; redact by default |
| Extensible | Design for future providers (eBPF, etc.) |

---

## Release Process

Maintainers handle releases. Process:

1. Update version in `Cargo.toml` (workspace)
2. Update `CHANGELOG.md`
3. Create release PR
4. After merge, tag release: `git tag v0.x.y`
5. GitHub Actions builds and publishes

See [Release Workflow](.github/workflows/release.yml) for details.

---

## Getting Help

- **Questions**: Open a [Discussion](https://github.com/ubundent/ubundent/discussions)
- **Bugs**: File a [Bug Report](.github/ISSUE_TEMPLATE/bug_report.yml)
- **Features**: File a [Feature Request](.github/ISSUE_TEMPLATE/feature_request.yml)
- **Security**: See [SECURITY.md](SECURITY.md)

---

Again, Thank you for contributing!

## License

By contributing, you agree that your contributions will be licensed under the project's dual license (MIT OR Apache-2.0).
