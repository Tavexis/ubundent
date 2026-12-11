-- UBUNDENT Initial Schema
-- Version: 1

-- Investigations table
CREATE TABLE IF NOT EXISTS investigations (
    id TEXT PRIMARY KEY,
    name TEXT,
    target_json TEXT NOT NULL,
    started_at TEXT NOT NULL,
    started_mono INTEGER NOT NULL,
    ended_at TEXT,
    ended_mono INTEGER,
    exit_status INTEGER,
    config_json TEXT NOT NULL,
    event_count INTEGER DEFAULT 0,
    process_count INTEGER DEFAULT 0,
    quality TEXT NOT NULL DEFAULT 'unknown',
    analysis_status TEXT NOT NULL DEFAULT 'pending',
    analysis_version TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Events table
CREATE TABLE IF NOT EXISTS events (
    id TEXT PRIMARY KEY,
    investigation_id TEXT NOT NULL REFERENCES investigations(id) ON DELETE CASCADE,
    event_type TEXT NOT NULL,
    timestamp_wall TEXT NOT NULL,
    timestamp_mono INTEGER NOT NULL,
    process_json TEXT,
    source TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    schema_version INTEGER NOT NULL,
    provenance TEXT NOT NULL DEFAULT 'observed',
    algorithm_version TEXT,
    supporting_events_json TEXT,
    confidence TEXT,
    created_at TEXT NOT NULL
);

-- Processes table
CREATE TABLE IF NOT EXISTS processes (
    id TEXT PRIMARY KEY,
    investigation_id TEXT NOT NULL REFERENCES investigations(id) ON DELETE CASCADE,
    pid INTEGER NOT NULL,
    start_time INTEGER NOT NULL,
    boot_id TEXT NOT NULL,
    ppid INTEGER,
    name TEXT,
    cmdline_json TEXT,
    first_seen_mono INTEGER NOT NULL,
    last_seen_mono INTEGER NOT NULL,
    exit_status INTEGER,
    created_at TEXT NOT NULL
);

-- Relationships table
CREATE TABLE IF NOT EXISTS relationships (
    id TEXT PRIMARY KEY,
    investigation_id TEXT NOT NULL REFERENCES investigations(id) ON DELETE CASCADE,
    rel_type TEXT NOT NULL,
    source_type TEXT NOT NULL,
    source_id TEXT NOT NULL,
    target_type TEXT NOT NULL,
    target_id TEXT NOT NULL,
    evidence_json TEXT NOT NULL,
    provenance TEXT NOT NULL,
    algorithm_version TEXT NOT NULL,
    confidence TEXT NOT NULL,
    created_at TEXT NOT NULL
);

-- Hypotheses table
CREATE TABLE IF NOT EXISTS hypotheses (
    id TEXT PRIMARY KEY,
    investigation_id TEXT NOT NULL REFERENCES investigations(id) ON DELETE CASCADE,
    description TEXT NOT NULL,
    supporting_evidence_json TEXT NOT NULL,
    contradicting_evidence_json TEXT NOT NULL,
    confidence TEXT NOT NULL DEFAULT 'insufficient',
    limitations TEXT,
    algorithm_version TEXT NOT NULL,
    created_at TEXT NOT NULL
);

-- Evidence table
CREATE TABLE IF NOT EXISTS evidence (
    id TEXT PRIMARY KEY,
    investigation_id TEXT NOT NULL REFERENCES investigations(id) ON DELETE CASCADE,
    event_id TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    hypothesis_id TEXT REFERENCES hypotheses(id) ON DELETE SET NULL,
    role TEXT NOT NULL,
    weight REAL NOT NULL,
    created_at TEXT NOT NULL
);

-- Schema migrations table
CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    applied_at TEXT NOT NULL,
    checksum TEXT NOT NULL
);

-- Indexes
CREATE INDEX IF NOT EXISTS idx_events_investigation_time ON events(investigation_id, timestamp_mono);
CREATE INDEX IF NOT EXISTS idx_events_investigation_type ON events(investigation_id, event_type);
CREATE INDEX IF NOT EXISTS idx_events_process ON events(process_json);

CREATE INDEX IF NOT EXISTS idx_processes_investigation ON processes(investigation_id);
CREATE INDEX IF NOT EXISTS idx_processes_pid_start ON processes(pid, start_time, boot_id);

CREATE INDEX IF NOT EXISTS idx_relationships_investigation ON relationships(investigation_id);
CREATE INDEX IF NOT EXISTS idx_relationships_source ON relationships(source_type, source_id);
CREATE INDEX IF NOT EXISTS idx_relationships_target ON relationships(target_type, target_id);

CREATE INDEX IF NOT EXISTS idx_hypotheses_investigation ON hypotheses(investigation_id);
CREATE INDEX IF NOT EXISTS idx_hypotheses_confidence ON hypotheses(confidence);

CREATE INDEX IF NOT EXISTS idx_evidence_hypothesis ON evidence(hypothesis_id);
CREATE INDEX IF NOT EXISTS idx_evidence_event ON evidence(event_id);