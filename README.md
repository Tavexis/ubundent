# UBUNDENT

**Linux execution investigation and causal debugging system**

[![CI](https://github.com/ubundent/ubundent/actions/workflows/ci.yml/badge.svg)](https://github.com/ubundent/ubundent/actions/workflows/ci.yml)
[![Security](https://github.com/ubundent/ubundent/actions/workflows/security.yml/badge.svg)](https://github.com/ubundent/ubundent/actions/workflows/security.yml)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.99%2B-orange.svg)](https://www.rust-lang.org)

---

## What is UBUNDENT?

UBUNDENT is a deterministic, evidence-driven execution investigation platform for Linux. It monitors selected applications, records their execution history, reconstructs relationships between observed events, and generates evidence-backed hypotheses explaining application failures.

### Core Question

> **What happened, what preceded it, what relationships exist between those events, and what evidence supports each possible explanation?**

UBUNDENT distinguishes between:
- **Directly observed facts** — Raw events collected from the system
- **Derived structural relationships** — Parent-child, same-process, temporal precedence
- **Temporal relationships** — Event ordering, durations, gaps
- **Possible causal relationships** — Hypotheses with supporting evidence
- **Unverified hypotheses** — Candidate explanations requiring more evidence
- **Missing or incomplete observations** — Explicitly tracked collection gaps

**UBUNDENT never automatically claims that temporal proximity proves causation.**

---

## Key Capabilities

| Capability | Description |
|------------|-------------|
| **Process Collection** | Monitors processes via `/proc` with composite identity (PID + start time + boot ID) |
| **Supervised Execution** | Launch and track applications with full lifecycle observation |
| **Event Storage** | SQLite-backed persistent investigations with schema migrations |
| **Timeline Reconstruction | Deterministic event ordering using monotonic and wall-clock timestamps |
| **Relationship Graphs** | Process trees, temporal precedence, explicit dependencies |
| **Causal Analysis** | Evidence-based hypothesis generation with confidence classifications |
| **CLI & TUI** | Full-featured command-line and keyboard-driven terminal interfaces |
| **Local-First** | No cloud, no telemetry, no hidden collection |

---

## Installation

### From Release (Recommended)

Download the latest release for your architecture from [GitHub Releases](https://github.com/ubundent/ubundent/releases):

```bash
# Linux x86_64
curl -L -o ubundent.tar.gz https://github.com/ubundent/ubundent/releases/download/v0.1.0/ubundent-v0.1.0-x86_64-unknown-linux-gnu.tar.gz
tar -xzf ubundent.tar.gz
sudo mv ubundent-v0.1.0-x86_64-unknown-linux-gnu/ubundent /usr/local/bin/

# Linux aarch64
curl -L -o ubundent.tar.gz https://github.com/ubundent/ubundent/releases/download/v0.1.0/ubundent-v0.1.0-aarch64-unknown-linux-gnu.tar.gz
tar -xzf ubundent.tar.gz
sudo mv ubundent-v0.1.0-aarch64-unknown-linux-gnu/ubundent /usr/local/bin/
```

Verify installation:
```bash
ubundent version
ubundent doctor
```

### From Source

Requirements:
- Rust 1.99+ (stable)
- Linux kernel 5.10+ (for procfs support)

```bash
git clone https://github.com/ubundent/ubundent.git
cd ubundent
cargo build --release --workspace --all-features
./target/release/ubundent version
```

---

## Quick Start

### 1. Run an Application Under Investigation

```bash
ubundent run -- ./my_application --arg1 --arg2
```

This launches `my_application` under UBUNDENT's supervision, collecting all process events.

### 2. List Investigations

```bash
ubundent investigate list
```

### 3. View Investigation Timeline

```bash
ubundent timeline <INVESTIGATION_ID>
```

### 4. Analyze for Failure Causes

```bash
ubundent investigate analyze <INVESTIGATION_ID>
```

### 5. Export Investigation Data

```bash
ubundent export <INVESTIGATION_ID> --format json > investigation.json
```

### 6. Launch Interactive TUI

```bash
ubundent tui
```

---

## CLI Reference

```
ubundent 0.1.0
Linux execution investigation and causal debugging system

USAGE:
    ubundent [OPTIONS] <COMMAND>

OPTIONS:
    -c, --config <PATH>        Configuration file path
    -v, --verbose              Increase verbosity
    -q, --quiet                Suppress non-error output
    --json                     Output in JSON format
    --no-color                 Disable colored output
    -h, --help                 Print help
    -V, --version              Print version

COMMANDS:
    run              Launch and monitor an application
    investigate      Investigation management commands
    timeline         Show investigation timeline
    graph            Show investigation relationship graph
    evidence         Show investigation evidence
    export           Export investigation data
    tui              Launch interactive terminal interface
    doctor           Check system compatibility and configuration
    config           Configuration management
    version          Print version information
    help             Print this message or the help of the given subcommand
```

### `ubundent run`

```bash
ubundent run [OPTIONS] -- <PROGRAM> [ARGS]...

OPTIONS:
    -i, --interval <MS>        Collection interval in milliseconds [default: 100]
    -m, --max-events <N>       Maximum events to collect [default: 100000]
    -n, --name <NAME>          Investigation name
    --no-capture-stdio         Don't capture stdout/stderr
    --redact-args <PATTERNS>   Regex patterns for argument redaction
```

### `ubundent investigate`

```bash
ubundent investigate <SUBCOMMAND>

SUBCOMMANDS:
    list       List all investigations
    show       Show investigation details
    analyze    Run causal analysis on investigation
    compare    Compare two investigations
    delete     Delete an investigation (with confirmation)
    reanalyze  Re-run analysis with current engine
```

### `ubundent timeline`

```bash
ubundent timeline <INVESTIGATION_ID> [OPTIONS]

OPTIONS:
    --from <TIMESTAMP>    Start time (ISO 8601 or relative)
    --to <TIMESTAMP>      End time (ISO 8601 or relative)
    --process <PID>       Filter by process
    --event-type <TYPE>   Filter by event type
    --format <FORMAT>     Output format: table, json, csv [default: table]
```

---

## Configuration

UBUNDENT uses a TOML configuration file. Default location:
- Linux: `~/.config/ubundent/config.toml`
- Can be overridden with `--config` flag or `UBUNDENT_CONFIG` environment variable

```toml
# ubundent config.toml
[database]
path = "~/.local/share/ubundent/ubundent.db"
wal_mode = true
foreign_keys = true

[collection]
interval_ms = 100
max_events = 100000
max_memory_mb = 512
redaction_patterns = [
    "(?i)password",
    "(?i)secret",
    "(?i)token",
    "(?i)api[_-]?key",
]

[retention]
max_investigations = 100
max_age_days = 30
auto_cleanup = true

[output]
default_format = "table"
color = "auto"
json_compact = false

[tui]
theme = "dark"
refresh_rate_hz = 10
mouse_enabled = false

[logging]
level = "info"
file = "~/.local/share/ubundent/ubundent.log"
max_file_size_mb = 10
max_files = 5
```

Run `ubundent config show` to see the effective configuration.

---

## Architecture

UBUNDENT is built as a modular Rust workspace:

```
crates/
├── ubundent-core       # Shared types, events, process identity, errors
├── ubundent-collector  # Procfs integration, process observation, supervised execution
├── ubundent-storage    # SQLite, migrations, repositories, queries
├── ubundent-graph      # Event/process relationship graphs
├── ubundent-analysis   # Temporal analysis, causal hypothesis engine
├── ubundent-cli        # Command definitions, argument parsing, output
└── ubundent-tui        # Ratatui-based terminal interface
```

### Data Flow

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│  Collector  │────▶│  Storage    │────▶│  Analysis   │
│  (procfs)   │     │  (SQLite)   │     │  (Graph +   │
└─────────────┘     └─────────────┘     │  Causal)    │
       ▲                   ▲            └──────┬──────┘
       │                   │                   │
       │            ┌──────┴──────┐            │
       │            │   Graph     │            │
       │            │  Engine     │            │
       │            └─────────────┘            │
       │                   │                   │
       └───────────────────┼───────────────────┘
                           ▼
                    ┌─────────────┐
                    │   CLI/TUI   │
                    └─────────────┘
```

---

## Security & Privacy

UBUNDENT is designed with privacy and security as core principles:

- **No telemetry** — Zero network communication unless explicitly configured
- **No cloud uploads** — All data stays on your machine
- **Local-first** — Database stored in user's local data directory
- **Argument redaction** — Configurable patterns to redact sensitive CLI args
- **No root required** — Works with standard user permissions
- **Safe process APIs** — No shell interpolation, uses `Command` API directly
- **Database permissions** — Restricted to user-only access

See [SECURITY.md](SECURITY.md) for vulnerability reporting and [docs/security.md](docs/security.md) for detailed security model.

---

## Development

### Prerequisites

- Rust 1.99+ (see `rust-toolchain.toml`)
- Linux development headers (`linux-headers`, `kernel-devel`, etc.)
- SQLite development libraries (`libsqlite3-dev`, `sqlite-devel`)

### Setup

```bash
git clone https://github.com/ubundent/ubundent.git
cd ubundent

# Install development tools
cargo install cargo-audit cargo-deny cargo-nextest

# Run checks
make check        # fmt, clippy, check
make test         # Run all tests
make build        # Build release binary
```

### Available Make Targets

```bash
make help         # Show all targets
make build        # Build release
make test         # Run tests
make check        # fmt + clippy + check
make lint         # clippy only
make fmt          # Format code
make docs         # Build documentation
make audit        # Security audit
make clean        # Clean build artifacts
```

### Running Tests

```bash
# Unit tests
cargo test --workspace

# Integration tests
cargo test --test integration

# With nextest (faster)
cargo nextest run --workspace
```

### Code Style

- `rustfmt` for formatting (config in `rustfmt.toml`)
- `clippy` for lints (config in `clippy.toml` and `Cargo.toml`)
- Conventional Commits for commit messages
- MSRV: Latest stable Rust

---

## Documentation

- [Architecture Overview](docs/architecture.md)
- [Event Model](docs/event-model.md)
- [Causality Model](docs/causality-model.md)
- [Database Schema](docs/database.md)
- [Security Model](docs/security.md)
- [Performance](docs/performance.md)
- [Contributing Guide](CONTRIBUTING.md)
- [Roadmap](docs/roadmap.md)

---

## Limitations

Current version (0.1.0) has the following known limitations:

- **Procfs polling** — Collection interval limited to ~10ms minimum; short-lived processes (< interval) may be missed
- **No eBPF support** — Kernel-level tracing not yet implemented
- **Linux only** — No macOS, Windows, or BSD support
- **Single-machine** — No distributed investigation correlation
- **No GUI** — TUI only; no web or native GUI
- **Schema evolution** — Migration system exists but downgrade paths not fully tested

See [docs/roadmap.md](docs/roadmap.md) for planned improvements.

---

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines on:
- Code standards
- Testing requirements
- Commit conventions
- Pull request process
- Review expectations

---

## License

UBUNDENT is dual-licensed under **MIT OR Apache-2.0** at your option.

See [LICENSE](LICENSE) for full license text.

---

## Acknowledgments

Built with:
- [Rust](https://www.rust-lang.org/)
- [Clap](https://github.com/clap-rs/clap) — CLI parsing
- [Ratatui](https://github.com/ratatui/ratatui) — Terminal UI
- [Rusqlite](https://github.com/rusqlite/rusqlite) — SQLite bindings
- [Petgraph](https://github.com/petgraph/petgraph) — Graph algorithms
- [Tracing](https://github.com/tokio-rs/tracing) — Diagnostics
- [Tokio](https://tokio.rs/) — Async runtime
- [Procfs](https://github.com/eminence/procfs) — /proc filesystem access