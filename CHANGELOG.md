# Changelog

All notable changes to UBUNDENT will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project structure and workspace configuration
- Cargo workspace with 7 crates (core, collector, storage, graph, analysis, cli, tui)
- GitHub Actions CI/CD workflows (ci, security, release)
- Dependabot configuration for automated dependency updates
- Issue templates (bug, feature, performance, documentation)
- Pull request template
- Comprehensive documentation (README, CONTRIBUTING, SECURITY, CODE_OF_CONDUCT)
- MIT OR Apache-2.0 dual licensing
- Rust toolchain configuration (stable, rustfmt, clippy)
- Code formatting and linting configuration
- EditorConfig and Git attributes

### Changed
- N/A

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- N/A

---

## [0.1.0] - TBD

### Added
- Foundation crate (ubundent-core) with shared types, errors, process identity
- Collector crate (ubundent-collector) with procfs integration
- Storage crate (ubundent-storage) with SQLite and migrations
- Graph crate (ubundent-graph) with relationship graph engine
- Analysis crate (ubundent-analysis) with temporal and causal analysis
- CLI crate (ubundent-cli) with command structure
- TUI crate (ubundent-tui) with Ratatui interface
- Database schema with investigations, events, processes, relationships, hypotheses, evidence tables
- Process identity using composite key (PID + start_time + boot_id)
- Supervised execution with `ubundent run`
- Investigation management (list, show, analyze, compare, export, delete)
- Timeline and graph visualization commands
- Configuration system with TOML config file
- Doctor command for system diagnostics
- Comprehensive test infrastructure
- Benchmark suite with Criterion

### Changed
- N/A

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- No telemetry or network communication
- Argument redaction for sensitive data
- Local-only database storage
- Safe process APIs (no shell interpolation)

---

## Release Notes Template

### [X.Y.Z] - YYYY-MM-DD

### Added
- Feature description

### Changed
- Change description

### Deprecated
- Deprecation notice

### Removed
- Removal notice

### Fixed
- Bug fix description

### Security
- Security improvement description

---

## Versioning Policy

- **MAJOR** — Breaking changes to public API, CLI, or data format
- **MINOR** — New features, backward compatible
- **PATCH** — Bug fixes, backward compatible

Pre-1.0 versions (0.x.y):
- Minor version increments may include breaking changes
- Patch versions are bug fixes only
- 1.0.0 will be the first stable release with API guarantees

---

## Links

- [GitHub Releases](https://github.com/ubundent/ubundent/releases)
- [Compare v0.1.0...main](https://github.com/ubundent/ubundent/compare/v0.1.0...main)