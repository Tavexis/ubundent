# UBUNDENT Architecture

## Overview

UBUNDENT is a modular, deterministic execution investigation platform for Linux. This document describes the high-level architecture, component responsibilities, data flow, and design decisions.

## System Context

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              User's Machine                                  │
│                                                                              │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐    ┌──────────┐  │
│  │   Target     │    │  UBUNDENT    │    │   SQLite     │    │  User    │  │
│  │ Application  │───▶│  Collector   │───▶│  Database    │◀──▶│  (CLI/   │  │
│  │  (Monitored) │    │  (procfs)    │    │  (Local)     │    │   TUI)   │  │
│  └──────────────┘    └──────┬───────┘    └──────────────┘    └──────────┘  │
│                             │                                               │
│                    ┌────────▼────────┐                                     │
│                    │  Analysis       │                                     │
│                    │  Engine         │                                     │
│                    │  (Graph +       │                                     │
│                    │   Causal)       │                                     │
│                    └─────────────────┘                                     │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Crate Architecture

```
ubundent/
├── crates/
│   ├── ubundent-core       # Foundation: types, errors, identities
│   ├── ubundent-collector  # Process observation via procfs
│   ├── ubundent-storage    # SQLite persistence, migrations, queries
│   ├── ubundent-graph      # Relationship graph construction & traversal
│   ├── ubundent-analysis   # Temporal analysis, causal hypotheses
│   ├── ubundent-cli        # Command-line interface
│   └── ubundent-tui        # Terminal user interface (Ratatui)
```

### Dependency Graph

```
ubundent-cli ──────┐
ubundent-tui ──────┤
                   ▼
ubundent-analysis ◀── ubundent-graph
       ▲                   ▲
       │                   │
       └───────┬───────────┘
               ▼
        ubundent-storage
               ▲
               │
        ubundent-collector
               ▲
               │
        ubundent-core
```

**Rule**: Core crates never depend on presentation crates (cli, tui).

---

## Core Domain Model

### Investigation

An investigation represents a complete monitored execution session.

```rust
pub struct Investigation {
    pub id: InvestigationId,           // UUID v7 (time-ordered)
    pub name: Option<String>,          // User-provided name
    pub target: TargetApplication,     // What was monitored
    pub started_at: DateTime<Utc>,     // Wall-clock start
    pub started_mono: MonoTime,        // Monotonic start
    pub ended_at: Option<DateTime<Utc>>,
    pub ended_mono: Option<MonoTime>,
    pub exit_status: Option<ExitStatus>,
    pub config: CollectionConfig,      // Collection parameters
    pub event_count: u64,
    pub process_count: u64,
    pub quality: CollectionQuality,    // Completeness assessment
    pub analysis_status: AnalysisStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

### Process Identity

**Critical**: Never rely on PID alone. UBUNDENT uses composite identity:

```rust
pub struct ProcessIdentity {
    pub pid: Pid,                      // Process ID
    pub start_time: SystemTime,        // Process start time (from /proc/<pid>/stat)
    pub boot_id: BootId,               // System boot ID (from /proc/sys/kernel/random/boot_id)
}
```

This handles:
- PID reuse (same PID, different process)
- Process disappearance between observations
- Cross-boot comparisons (different boot_id)

### Event Model

Every event has:

```rust
pub struct Event {
    pub id: EventId,                   // UUID v7
    pub investigation_id: InvestigationId,
    pub event_type: EventType,         // Discriminated enum
    pub timestamp_wall: DateTime<Utc>, // Wall-clock (human readable)
    pub timestamp_mono: MonoTime,      // Monotonic (durations, ordering)
    pub process: Option<ProcessIdentity>,
    pub source: CollectionSource,      // Procfs, Ebpf, Manual, etc.
    pub payload: EventPayload,         // Structured, versioned
    pub schema_version: u32,           // For migration compatibility
    pub provenance: Provenance,        // Observed vs Inferred
}
```

#### Event Types (Initial)

| Type | Description | Payload |
|------|-------------|---------|
| `ProcessObserved` | Periodic snapshot of running process | ResourceSnapshot |
| `ProcessStarted` | New process detected | ProcessInfo (cmdline, cwd, env*) |
| `ProcessExited` | Process terminated normally | ExitStatus, rusage |
| `ProcessDisappeared` | Process gone between polls | LastKnownState |
| `ResourceSnapshot` | Periodic resource measurement | CPU, Memory, FDs, Threads |
| `CollectionGap` | Gap in observation | Duration, Reason |

### Relationship Model

Relationships are explicit, evidence-backed edges in the graph:

```rust
pub struct Relationship {
    pub id: RelationshipId,
    pub investigation_id: InvestigationId,
    pub rel_type: RelationshipType,
    pub source: NodeId,                // Event, Process, or Investigation
    pub target: NodeId,
    pub evidence: Vec<EvidenceRef>,    // Supporting event IDs
    pub provenance: Provenance,        // Observed vs Derived
    pub algorithm_version: String,     // For reproducibility
    pub confidence: Confidence,        // Evidence strength
    pub created_at: DateTime<Utc>,
}
```

#### Relationship Types

| Type | Description | Evidence |
|------|-------------|----------|
| `TemporalPrecedence` | A happened before B | Timestamp ordering |
| `SameProcess` | Events from same process identity | ProcessIdentity match |
| `ParentChild` | Parent-child process relationship | PPID + start time |
| `SharedInvestigation` | Events in same investigation | InvestigationId |
| `SupervisedExecution` | Launched by UBUNDENT | Run command metadata |
| `ExplicitlyObservedDependency` | Explicit dependency observed | File, socket, pipe, etc. |

**Key Principle**: `TemporalPrecedence` ≠ Causation. Never auto-promote.

---

## Data Flow

### Collection Pipeline

```
┌─────────────┐   ┌──────────────┐   ┌─────────────┐   ┌──────────────┐
│  Procfs     │   │  Identity    │   │  Event      │   │  Batch       │
│  Scanner    │──▶│  Resolver    │──▶│  Normalizer │──▶│  Writer      │
│  (poll)     │   │  (PID+start) │   │  (validate) │   │  (txn)       │
└─────────────┘   └──────────────┘   └─────────────┘   └──────────────┘
       │                                    │                    │
       │                         ┌──────────▼──────────┐         │
       │                         │  Gap Detector       │         │
       │                         │  (missing PIDs,     │         │
       │                         │   clock jumps)      │         │
       │                         └─────────────────────┘         │
       │                                                         │
       ▼                                                         ▼
┌─────────────┐                                       ┌──────────────┐
│  Supervised │                                       │  SQLite      │
│  Execution  │                                       │  (WAL mode)  │
│  (spawn)    │                                       └──────────────┘
└─────────────┘
```

### Analysis Pipeline

```
┌─────────────┐   ┌──────────────┐   ┌─────────────┐   ┌──────────────┐
│  Event      │   │  Temporal    │   │  Graph      │   │  Hypothesis  │
│  Loader     │──▶│  Analyzer    │──▶│  Builder    │──▶│  Generator   │
│  (filtered) │   │  (ordering,  │   │  (nodes,    │   │  (candidates,│
└─────────────┘   │   durations) │   │   edges)    │   │   evidence)  │
                  └──────────────┘   └─────────────┘   └──────┬───────┘
                                                               │
                                              ┌────────────────▼────────────────┐
                                              │  Evidence Evaluator             │
                                              │  (support/contradict, confidence)│
                                              └────────────────┬────────────────┘
                                                                   │
                                              ┌────────────────▼────────────────┐
                                              │  Ranker & Formatter             │
                                              │  (deterministic, reproducible)  │
                                              └─────────────────────────────────┘
```

---

## Storage Architecture

### SQLite Schema (Logical)

```sql
-- Core tables
CREATE TABLE investigations (
    id TEXT PRIMARY KEY,              -- UUID v7
    name TEXT,
    target_json TEXT NOT NULL,        -- Serialized TargetApplication
    started_at TEXT NOT NULL,         -- ISO 8601
    started_mono INTEGER NOT NULL,    -- Nanoseconds since boot
    ended_at TEXT,
    ended_mono INTEGER,
    exit_status INTEGER,
    config_json TEXT NOT NULL,
    event_count INTEGER DEFAULT 0,
    process_count INTEGER DEFAULT 0,
    quality TEXT NOT NULL,
    analysis_status TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE events (
    id TEXT PRIMARY KEY,              -- UUID v7
    investigation_id TEXT NOT NULL REFERENCES investigations(id),
    event_type TEXT NOT NULL,
    timestamp_wall TEXT NOT NULL,
    timestamp_mono INTEGER NOT NULL,
    process_json TEXT,                -- Serialized ProcessIdentity
    source TEXT NOT NULL,
    payload_json TEXT NOT NULL,       -- Versioned JSON
    schema_version INTEGER NOT NULL,
    provenance TEXT NOT NULL,         -- 'observed' | 'inferred'
    created_at TEXT NOT NULL
);

CREATE TABLE processes (
    id TEXT PRIMARY KEY,              -- Composite: PID:start_time:boot_id
    investigation_id TEXT NOT NULL REFERENCES investigations(id),
    pid INTEGER NOT NULL,
    start_time INTEGER NOT NULL,      -- Nanoseconds since boot
    boot_id TEXT NOT NULL,
    ppid INTEGER,
    name TEXT,
    cmdline_json TEXT,
    first_seen_mono INTEGER NOT NULL,
    last_seen_mono INTEGER NOT NULL,
    exit_status INTEGER,
    created_at TEXT NOT NULL
);

CREATE TABLE relationships (
    id TEXT PRIMARY KEY,
    investigation_id TEXT NOT NULL REFERENCES investigations(id),
    rel_type TEXT NOT NULL,
    source_type TEXT NOT NULL,        -- 'event' | 'process' | 'investigation'
    source_id TEXT NOT NULL,
    target_type TEXT NOT NULL,
    target_id TEXT NOT NULL,
    evidence_json TEXT NOT NULL,      -- Array of event IDs
    provenance TEXT NOT NULL,
    algorithm_version TEXT NOT NULL,
    confidence TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE hypotheses (
    id TEXT PRIMARY KEY,
    investigation_id TEXT NOT NULL REFERENCES investigations(id),
    description TEXT NOT NULL,
    supporting_evidence_json TEXT NOT NULL,
    contradicting_evidence_json TEXT NOT NULL,
    confidence TEXT NOT NULL,         -- 'insufficient' | 'weak' | 'moderate' | 'strong' | 'established'
    limitations TEXT,
    algorithm_version TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE evidence (
    id TEXT PRIMARY KEY,
    investigation_id TEXT NOT NULL REFERENCES investigations(id),
    event_id TEXT NOT NULL REFERENCES events(id),
    hypothesis_id TEXT REFERENCES hypotheses(id),
    role TEXT NOT NULL,               -- 'supports' | 'contradicts' | 'context'
    weight REAL NOT NULL,             -- 0.0 - 1.0
    created_at TEXT NOT NULL
);

CREATE TABLE schema_migrations (
    version INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    applied_at TEXT NOT NULL,
    checksum TEXT NOT NULL
);
```

### Indexes

```sql
-- Event timeline queries
CREATE INDEX idx_events_investigation_time ON events(investigation_id, timestamp_mono);
CREATE INDEX idx_events_investigation_type ON events(investigation_id, event_type);
CREATE INDEX idx_events_process ON events(process_json);  -- JSON extract

-- Process queries
CREATE INDEX idx_processes_investigation ON processes(investigation_id);
CREATE INDEX idx_processes_pid_start ON processes(pid, start_time, boot_id);

-- Relationship queries
CREATE INDEX idx_relationships_investigation ON relationships(investigation_id);
CREATE INDEX idx_relationships_source ON relationships(source_type, source_id);
CREATE INDEX idx_relationships_target ON relationships(target_type, target_id);

-- Hypothesis queries
CREATE INDEX idx_hypotheses_investigation ON hypotheses(investigation_id);
CREATE INDEX idx_hypotheses_confidence ON hypotheses(confidence);

-- Evidence queries
CREATE INDEX idx_evidence_hypothesis ON evidence(hypothesis_id);
CREATE INDEX idx_evidence_event ON evidence(event_id);
```

### Migration Strategy

- **Up-only migrations** — No down migrations in production
- **Versioned** — Each migration has sequential version number
- **Checksummed** — Detect accidental modification
- **Transactional** — Each migration in single transaction
- **Idempotent** — Safe to re-run (IF NOT EXISTS)

---

## Collector Design

### Procfs Integration

```rust
pub struct ProcfsCollector {
    config: CollectionConfig,
    scanner: ProcfsScanner,
    identity_cache: IdentityCache,
    gap_detector: GapDetector,
    event_sender: mpsc::Sender<RawEvent>,
    shutdown: CancellationToken,
}
```

### Polling Loop

```
┌─────────────────────────────────────────────────────────────────┐
│                    Collection Loop (100ms default)               │
├─────────────────────────────────────────────────────────────────┤
│  1. Read /proc/<pid>/stat for all PIDs                          │
│  2. Resolve identities (PID + start_time + boot_id)             │
│  3. Detect changes:                                             │
│     - New PIDs         → ProcessStarted                         │
│     - Missing PIDs     → ProcessDisappeared                     │
│     - State changes    → ProcessObserved                        │
│     - Exited (zombie)  → ProcessExited                          │
│  4. Resource snapshots for tracked processes                    │
│  5. Detect gaps (clock jumps, missed polls)                     │
│  6. Batch events → send to writer                               │
└─────────────────────────────────────────────────────────────────┘
```

### Supervised Execution

```rust
pub async fn run_supervised(config: RunConfig) -> anyhow::Result<InvestigationId> {
    // 1. Create investigation record
    // 2. Spawn child process with std::process::Command
    // 3. Track child PID + all descendants
    // 4. Collect until process tree exits
    // 5. Finalize investigation
}
```

### Gap Detection

- **Missed polls**: Expected interval vs actual interval
- **Clock jumps**: Monotonic clock discontinuities
- **PID churn**: Rapid appear/disappear (short-lived processes)
- **Permission denied**: Track inaccessible PIDs

---

## Graph Engine

### Graph Structure

```rust
pub struct InvestigationGraph {
    nodes: NodeArena<Node>,           // petgraph::stable_graph::StableGraph
    edges: EdgeArena<Edge>,
    indices: HashMap<NodeId, NodeIndex>,
}
```

### Node Types

| Node Type | ID Format | Description |
|-----------|-----------|-------------|
| Event | `evt:<uuid>` | Individual event |
| Process | `proc:<pid>:<start>:<boot>` | Process identity |
| Investigation | `inv:<uuid>` | Root node |

### Edge Types

Correspond to `RelationshipType` with full evidence tracking.

### Traversal Operations

- **Neighborhood** — N-hop neighbors with filtering
- **Subgraph** — Extract connected component
- **Paths** — All paths between nodes (bounded depth)
- **Cycles** — Detect circular dependencies
- **Temporal ordering** — Topological sort by timestamp

---

## Analysis Engine

### Temporal Analysis

- **Event ordering** — Monotonic timestamps for causality-relevant ordering
- **Durations** — Process lifetime, time between events
- **Grouping** — By process, by time window, by event type
- **Gap analysis** — Missing expected events

### Causal Hypothesis Generation

```
Input: Investigation events + graph
         │
         ▼
┌──────────────────────────────────────────────────────────────┐
│  Candidate Generation                                         │
│  - Failure events (non-zero exit, signals, disappearances)   │
│  - Preceding events (temporal window)                        │
│  - Related processes (parent, children, siblings)            │
│  - Resource anomalies (OOM, CPU starvation, FD exhaustion)   │
└──────────────────────────────────────────────────────────────┘
         │
         ▼
┌──────────────────────────────────────────────────────────────┐
│  Evidence Evaluation                                          │
│  For each candidate:                                          │
│  - Supporting events (direct observation)                    │
│  - Contradicting events (alternative explanations)           │
│  - Missing expected events (gaps)                            │
│  - Confidence classification                                 │
└──────────────────────────────────────────────────────────────┘
         │
         ▼
┌──────────────────────────────────────────────────────────────┐
│  Ranking & Output                                             │
│  - Deterministic sort (confidence, evidence count, time)     │
│  - Algorithm version tracked                                 │
│  - Full provenance chain                                     │
└──────────────────────────────────────────────────────────────┘
```

### Confidence Classifications

| Level | Criteria |
|-------|----------|
| `Insufficient` | No direct evidence; only temporal proximity |
| `Weak` | Some correlating events; alternative explanations exist |
| `Moderate` | Multiple supporting events; few contradictions |
| `Strong` | Direct evidence chain; contradictions resolved |
| `Established` | Verified causal mechanism; reproducible |

---

## CLI/TUI Architecture

### CLI Command Structure

```
ubundent
├── run                 # Launch & monitor
├── investigate
│   ├── list
│   ├── show
│   ├── analyze
│   ├── compare
│   ├── delete
│   └── reanalyze
├── timeline
├── graph
├── evidence
├── export
├── tui
├── doctor
├── config
│   └── show
└── version
```

### TUI Layout

```
┌─────────────────────────────────────────────────────────────┐
│  UBUNDENT - Investigation: abc123...                    [?] │
├──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────────┤
│Overv │Time- │Proc  │Graph │Evid. │Hypo. │Compar│Settings │
│iew   │line  │Tree  │      │ence  │theses│ison  │         │
├──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────────┤
│      │      │      │      │      │      │      │         │
│      │      │      │      │      │      │      │         │
│  Content Panel (scrollable, filterable, searchable)        │
│      │      │      │      │      │      │      │         │
│      │      │      │      │      │      │      │         │
├──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────────┤
│  Status: Ready | Events: 1,234 | Processes: 56 | [F1] Help │
└─────────────────────────────────────────────────────────────┘
```

---

## Design Decisions

### ADR 001: Monotonic Timestamps for Ordering

**Decision**: Use `CLOCK_MONOTONIC` for all duration and ordering calculations.

**Rationale**: Wall-clock time can jump (NTP, manual changes). Monotonic is stable within a boot session.

**Consequence**: Cross-boot comparisons require boot_id correlation.

### ADR 002: Composite Process Identity

**Decision**: Identify processes by (PID, start_time, boot_id).

**Rationale**: PID reuse is frequent on Linux. Start time from `/proc/<pid>/stat` + boot_id from `/proc/sys/kernel/random/boot_id` uniquely identifies a process instance.

**Consequence**: Slightly more storage; requires reading boot_id at startup.

### ADR 003: SQLite with WAL Mode

**Decision**: Use SQLite in WAL mode for storage.

**Rationale**: Single file, ACID, concurrent readers, no server, excellent tooling, embeddable.

**Consequence**: Not distributed; single-writer limitation (acceptable for local tool).

### ADR 004: Explicit Temporal vs Causal Separation

**Decision**: Never auto-infer causation from temporal precedence.

**Rationale**: Core philosophy — evidence-driven, not correlation-driven.

**Consequence**: More manual analysis required; fewer false positives.

### ADR 005: No Required Async in Core

**Decision**: Core crates (core, collector, storage, graph, analysis) are synchronous.

**Rationale**: Simpler reasoning, easier testing, no executor coupling. Async only at boundaries (CLI, TUI).

**Consequence**: Collector polling is blocking; use `spawn_blocking` in async contexts.

### ADR 006: Deterministic Analysis

**Decision**: Same input + same config + same version = same output.

**Rationale**: Reproducibility essential for debugging and trust.

**Consequence**: No random seeds, no non-deterministic iteration, fixed sort orders.

---

## Future Extensibility

### Collection Providers (Pluggable)

```rust
#[async_trait]
pub trait EventCollector: Send + Sync {
    async fn start(&mut self) -> anyhow::Result<()>;
    async fn stop(&mut self) -> anyhow::Result<()>;
    fn events(&self) -> mpsc::Receiver<RawEvent>;
    fn health(&self) -> CollectorHealth;
}

pub struct ProcfsCollector { ... }
pub struct EbpfCollector { ... }      // Future
pub struct KernelTracingCollector { ... } // Future
```

### Analysis Plugins

```rust
pub trait HypothesisGenerator: Send + Sync {
    fn name(&self) -> &'static str;
    fn version(&self) -> &'static str;
    fn generate(&self, ctx: &AnalysisContext) -> Vec<Hypothesis>;
}
```

### Export Formats

```rust
pub trait ExportFormat: Send + Sync {
    fn name(&self) -> &'static str;
    fn extension(&self) -> &'static str;
    fn export(&self, investigation: &Investigation, writer: &mut dyn Write) -> anyhow::Result<()>;
}
```

---

## Performance Considerations

| Component | Strategy |
|-----------|----------|
| Collector | Bounded channels, batch writes, configurable interval |
| Storage | WAL mode, prepared statements, bulk inserts, indexes |
| Graph | petgraph StableGraph, incremental updates, subgraph extraction |
| Analysis | Streaming processing, bounded memory, parallel where beneficial |
| TUI | Virtualized lists, lazy loading, 10-30 FPS target |

---

## Security Boundaries

```
┌─────────────────────────────────────────────────────────────┐
│                      Trust Boundary                          │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│   User Input (CLI args, config) ──▶ Validation ──▶ Core    │
│                                                              │
│   Procfs (kernel) ──▶ Parsing/Validation ──▶ Core          │
│                                                              │
│   SQLite (local file) ──▶ Validation on read ──▶ Core      │
│                                                              │
│   Core ──▶ Serialization ──▶ CLI/TUI (display only)        │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

- No network I/O in core
- No shell command execution
- All external input validated
- Database opened read-only for analysis
- Redaction applied before storage

---

*This architecture document is a living document. Update when significant changes are made.*