//! Repository implementations for data access.

use rusqlite::{params, Connection, Result as SqliteResult, Row, ToSql};
use ubundent_core::{
    time::{MonoTime, WallTime},
    CollectionConfig, CoreError, CoreResult, Event, EventId, EventPayload, EventType,
    Investigation, InvestigationFilter, InvestigationId, ObservationQuality, ProcessIdentity,
    ProvenanceMeta, TargetApplication,
};

/// Investigation repository.
pub struct InvestigationRepository<'a> {
    conn: &'a Connection,
}

impl<'a> InvestigationRepository<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Insert a new investigation.
    pub fn insert(
        &self,
        inv: &Investigation,
    ) -> CoreResult<()> {
        self.conn.execute(
            "INSERT INTO investigations (id, name, target_json, started_at, started_mono, ended_at, ended_mono, exit_status, config_json, event_count, process_count, quality, analysis_status, analysis_version, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                inv.id.to_string(),
                inv.name,
                serde_json::to_string(&inv.target).map_err(|e| CoreError::Serialization { source: e })?,
                inv.started_at.to_rfc3339(),
                inv.started_mono.as_nanos() as i64,
                inv.ended_at.map(|t| t.to_rfc3339()),
                inv.ended_mono.map(|t| t.as_nanos() as i64),
                inv.exit_status.map(|s| format!("{}", s)),
                serde_json::to_string(&inv.config).map_err(|e| CoreError::Serialization { source: e })?,
                inv.event_count as i64,
                inv.process_count as i64,
                format!("{}", inv.quality),
                format!("{}", inv.analysis_status),
                inv.analysis_version,
                inv.created_at.to_rfc3339(),
                inv.updated_at.to_rfc3339(),
            ],
        ).map_err(|e| CoreError::Sqlite { source: e })?;
        Ok(())
    }

    /// Update an existing investigation.
    pub fn update(
        &self,
        inv: &Investigation,
    ) -> CoreResult<()> {
        self.conn.execute(
            "UPDATE investigations SET name = ?, ended_at = ?, ended_mono = ?, exit_status = ?, event_count = ?, process_count = ?, quality = ?, analysis_status = ?, analysis_version = ?, updated_at = ?
             WHERE id = ?",
            params![
                inv.name,
                inv.ended_at.map(|t| t.to_rfc3339()),
                inv.ended_mono.map(|t| t.as_nanos() as i64),
                inv.exit_status.map(|s| format!("{}", s)),
                inv.event_count as i64,
                inv.process_count as i64,
                format!("{}", inv.quality),
                format!("{}", inv.analysis_status),
                inv.analysis_version,
                inv.updated_at.to_rfc3339(),
                inv.id.to_string(),
            ],
        ).map_err(|e| CoreError::Sqlite { source: e })?;
        Ok(())
    }

    /// Find investigation by ID.
    pub fn find_by_id(
        &self,
        id: InvestigationId,
    ) -> CoreResult<Option<Investigation>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, target_json, started_at, started_mono, ended_at, ended_mono, exit_status, config_json, event_count, process_count, quality, analysis_status, analysis_version, created_at, updated_at
             FROM investigations WHERE id = ?"
        ).map_err(|e| CoreError::Sqlite { source: e })?;

        let mut rows = stmt
            .query(params![id.to_string()])
            .map_err(|e| CoreError::Sqlite { source: e })?;
        if let Some(row) = rows.next().map_err(|e| CoreError::Sqlite { source: e })? {
            Ok(Some(row_to_investigation(row)?))
        } else {
            Ok(None)
        }
    }

    /// List investigations with filter.
    pub fn list(
        &self,
        filter: &InvestigationFilter,
    ) -> CoreResult<Vec<Investigation>> {
        let mut query = String::from(
            "SELECT id, name, target_json, started_at, started_mono, ended_at, ended_mono, exit_status, config_json, event_count, process_count, quality, analysis_status, analysis_version, created_at, updated_at
             FROM investigations WHERE 1=1"
        );
        let mut params_vec: Vec<String> = Vec::new();

        if let Some(from) = filter.from {
            query.push_str(" AND started_at >= ?");
            params_vec.push(from.to_rfc3339());
        }
        if let Some(to) = filter.to {
            query.push_str(" AND started_at <= ?");
            params_vec.push(to.to_rfc3339());
        }
        if let Some(app) = &filter.application {
            query.push_str(" AND target_json LIKE ?");
            params_vec.push(format!("%{}%", app));
        }
        if let Some(status) = filter.exit_status {
            query.push_str(" AND exit_status = ?");
            params_vec.push(format!("{}", status));
        }
        if let Some(status) = filter.analysis_status {
            query.push_str(" AND analysis_status = ?");
            params_vec.push(format!("{}", status));
        }
        if let Some(prefix) = &filter.id_prefix {
            query.push_str(" AND id LIKE ?");
            params_vec.push(format!("{}%", prefix));
        }

        query.push_str(" ORDER BY started_at DESC");

        if let Some(limit) = filter.limit {
            query.push_str(" LIMIT ?");
            params_vec.push(limit.to_string());
        }
        if let Some(offset) = filter.offset {
            query.push_str(" OFFSET ?");
            params_vec.push(offset.to_string());
        }

        let mut stmt = self
            .conn
            .prepare(&query)
            .map_err(|e| CoreError::Sqlite { source: e })?;
        let param_refs: Vec<&dyn ToSql> = params_vec.iter().map(|p| p as &dyn ToSql).collect();
        let rows = stmt.query_map(param_refs.as_slice(), |row| row_to_investigation(row))?;
        rows.collect::<SqliteResult<Vec<_>>>()
            .map_err(|e| CoreError::Sqlite { source: e })
    }

    /// Delete an investigation.
    pub fn delete(
        &self,
        id: InvestigationId,
    ) -> CoreResult<bool> {
        let rows = self
            .conn
            .execute("DELETE FROM investigations WHERE id = ?", params![id.to_string()])
            .map_err(|e| CoreError::Sqlite { source: e })?;
        Ok(rows > 0)
    }

    /// Count investigations.
    pub fn count(&self) -> CoreResult<u64> {
        let count: u64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM investigations", [], |row| row.get(0))
            .map_err(|e| CoreError::Sqlite { source: e })?;
        Ok(count)
    }
}

/// Event repository.
pub struct EventRepository<'a> {
    conn: &'a mut Connection,
}

impl<'a> EventRepository<'a> {
    pub fn new(conn: &'a mut Connection) -> Self {
        Self { conn }
    }

    /// Insert a batch of events.
    pub fn insert_batch(
        &mut self,
        events: &[Event],
    ) -> CoreResult<()> {
        let tx = self
            .conn
            .transaction()
            .map_err(|e| CoreError::Sqlite { source: e })?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO events (id, investigation_id, event_type, timestamp_wall, timestamp_mono, process_json, source, payload_json, schema_version, provenance, algorithm_version, supporting_events_json, confidence, created_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
            ).map_err(|e| CoreError::Sqlite { source: e })?;

            for event in events {
                stmt.execute(params![
                    event.id.to_string(),
                    event.investigation_id.to_string(),
                    format!("{}", event.event_type),
                    event.timestamp_wall.to_rfc3339(),
                    event.timestamp_mono.as_nanos() as i64,
                    event
                        .process
                        .as_ref()
                        .map(|p| serde_json::to_string(p).unwrap_or_default()),
                    format!("{}", event.source),
                    serde_json::to_string(&event.payload)
                        .map_err(|e| CoreError::Serialization { source: e })?,
                    event.schema_version as i32,
                    format!("{}", event.provenance.provenance),
                    event.provenance.algorithm_version,
                    event.provenance.supporting_events_json(),
                    event.provenance.confidence.map(|c| format!("{}", c)),
                    chrono::Utc::now().to_rfc3339(),
                ])
                .map_err(|e| CoreError::Sqlite { source: e })?;
            }
        }
        tx.commit().map_err(|e| CoreError::Sqlite { source: e })?;
        Ok(())
    }

    /// Get events for an investigation.
    pub fn find_by_investigation(
        &self,
        investigation_id: InvestigationId,
        limit: Option<u32>,
    ) -> CoreResult<Vec<Event>> {
        let mut query = String::from(
            "SELECT id, investigation_id, event_type, timestamp_wall, timestamp_mono, process_json, source, payload_json, schema_version, provenance, algorithm_version, supporting_events_json, confidence, created_at
             FROM events WHERE investigation_id = ? ORDER BY timestamp_mono ASC"
        );
        let mut params_vec = vec![investigation_id.to_string()];

        if let Some(limit) = limit {
            query.push_str(" LIMIT ?");
            params_vec.push(limit.to_string());
        }

        let mut stmt = self
            .conn
            .prepare(&query)
            .map_err(|e| CoreError::Sqlite { source: e })?;
        let param_refs: Vec<&dyn ToSql> = params_vec.iter().map(|p| p as &dyn ToSql).collect();
        let rows = stmt.query_map(param_refs.as_slice(), |row| row_to_event(row))?;
        rows.collect::<SqliteResult<Vec<_>>>()
            .map_err(|e| CoreError::Sqlite { source: e })
    }
}

/// Process repository.
pub struct ProcessRepository<'a> {
    conn: &'a Connection,
}

impl<'a> ProcessRepository<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Insert or update a process.
    pub fn upsert(
        &self,
        process: &ProcessIdentity,
        investigation_id: InvestigationId,
        ppid: Option<i32>,
        name: Option<String>,
        cmdline: Option<Vec<String>>,
        first_seen: MonoTime,
        last_seen: MonoTime,
        exit_status: Option<ubundent_core::event::ExitStatus>,
    ) -> CoreResult<()> {
        let key = process.key();
        self.conn.execute(
            "INSERT INTO processes (id, investigation_id, pid, start_time, boot_id, ppid, name, cmdline_json, first_seen_mono, last_seen_mono, exit_status, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET
                last_seen_mono = excluded.last_seen_mono,
                exit_status = excluded.exit_status",
            params![
                key.to_string(),
                investigation_id.to_string(),
                process.pid.as_raw(),
                process.start_time.as_nanos() as i64,
                process.boot_id.as_str(),
                ppid,
                name,
                cmdline.map(|c| serde_json::to_string(&c)).transpose().map_err(|e| CoreError::Serialization { source: e })?,
                first_seen.as_nanos() as i64,
                last_seen.as_nanos() as i64,
                exit_status.map(|s| format!("{}", s)),
                chrono::Utc::now().to_rfc3339(),
            ],
        ).map_err(|e| CoreError::Sqlite { source: e })?;
        Ok(())
    }

    /// Get processes for an investigation.
    pub fn find_by_investigation(
        &self,
        investigation_id: InvestigationId,
    ) -> CoreResult<Vec<ProcessIdentity>> {
        let mut stmt = self
            .conn
            .prepare("SELECT pid, start_time, boot_id FROM processes WHERE investigation_id = ?")
            .map_err(|e| CoreError::Sqlite { source: e })?;
        let rows = stmt
            .query_map(params![investigation_id.to_string()], |row| {
                let pid: i32 = row.get(0)?;
                let start_time: i64 = row.get(1)?;
                let boot_id: String = row.get(2)?;
                ProcessIdentity::from_raw(pid, start_time as u64, boot_id)
                    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
            })
            .map_err(|e| CoreError::Sqlite { source: e })?;
        rows.collect::<SqliteResult<Vec<_>>>()
            .map_err(|e| CoreError::Sqlite { source: e })
    }
}

/// Convert row to Investigation.
fn row_to_investigation(row: &Row) -> SqliteResult<Investigation> {
    let target: TargetApplication = serde_json::from_str(&row.get::<_, String>(2)?)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let config: CollectionConfig = serde_json::from_str(&row.get::<_, String>(8)?)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;

    let started_at_str: String = row.get(3)?;
    let started_at_dt = chrono::DateTime::parse_from_rfc3339(&started_at_str)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let started_at = WallTime::from_unix_nanos(started_at_dt.timestamp_nanos_opt().unwrap_or(0));

    let ended_at = row
        .get::<_, Option<String>>(5)?
        .map(|s| {
            let dt = chrono::DateTime::parse_from_rfc3339(&s)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
                .ok()?;
            Some(WallTime::from_unix_nanos(dt.timestamp_nanos_opt().unwrap_or(0)))
        })
        .flatten();

    let created_at_str: String = row.get(14)?;
    let created_at = chrono::DateTime::parse_from_rfc3339(&created_at_str)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?
        .with_timezone(&chrono::Utc);

    let updated_at_str: String = row.get(15)?;
    let updated_at = chrono::DateTime::parse_from_rfc3339(&updated_at_str)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?
        .with_timezone(&chrono::Utc);

    Ok(Investigation {
        id: InvestigationId::parse(&row.get::<_, String>(0)?)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?,
        name: row.get(1)?,
        target,
        started_at,
        started_mono: MonoTime::from_nanos(row.get::<_, i64>(4)? as u64),
        ended_at,
        ended_mono: row
            .get::<_, Option<i64>>(6)?
            .map(|v| MonoTime::from_nanos(v as u64)),
        exit_status: row
            .get::<_, Option<String>>(7)?
            .and_then(|s| parse_exit_status(&s)),
        config,
        event_count: row.get::<_, i64>(9)? as u64,
        process_count: row.get::<_, i64>(10)? as u64,
        quality: parse_quality(&row.get::<_, String>(11)?),
        analysis_status: parse_analysis_status(&row.get::<_, String>(12)?),
        analysis_version: row.get(13)?,
        created_at,
        updated_at,
    })
}

/// Convert row to Event.
fn row_to_event(row: &Row) -> SqliteResult<Event> {
    let payload: EventPayload = serde_json::from_str(&row.get::<_, String>(7)?)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let provenance = ProvenanceMeta {
        provenance: parse_provenance(&row.get::<_, String>(9)?),
        source: Some(parse_collection_source(&row.get::<_, String>(5)?)),
        algorithm_version: row.get(10)?,
        supporting_events: row
            .get::<_, Option<String>>(11)?
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default(),
        confidence: row
            .get::<_, Option<String>>(12)?
            .and_then(|s| parse_confidence(&s)),
        recorded_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(13)?)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?
            .with_timezone(&chrono::Utc),
    };

    let timestamp_wall_str: String = row.get(3)?;
    let timestamp_wall_dt = chrono::DateTime::parse_from_rfc3339(&timestamp_wall_str)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let timestamp_wall =
        WallTime::from_unix_nanos(timestamp_wall_dt.timestamp_nanos_opt().unwrap_or(0));

    Ok(Event {
        id: EventId::parse(&row.get::<_, String>(0)?)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?,
        investigation_id: InvestigationId::parse(&row.get::<_, String>(1)?)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?,
        event_type: parse_event_type(&row.get::<_, String>(2)?)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?,
        timestamp_wall,
        timestamp_mono: MonoTime::from_nanos(row.get::<_, i64>(4)? as u64),
        process: row
            .get::<_, Option<String>>(5)?
            .and_then(|s| serde_json::from_str(&s).ok()),
        source: parse_collection_source(&row.get::<_, String>(5)?),
        payload,
        schema_version: row.get::<_, i32>(8)? as u32,
        provenance,
    })
}

// Helper parsing functions
fn parse_exit_status(s: &str) -> Option<ubundent_core::event::ExitStatus> {
    if s.starts_with("exit(") && s.ends_with(")") {
        let code: i32 = s[5..s.len() - 1].parse().ok()?;
        Some(ubundent_core::event::ExitStatus::Exited(code))
    } else if s.starts_with("signal(") && s.ends_with(")") {
        let sig: i32 = s[7..s.len() - 1].parse().ok()?;
        Some(ubundent_core::event::ExitStatus::Signaled(sig))
    } else {
        None
    }
}

fn parse_quality(s: &str) -> ObservationQuality {
    match s {
        "Complete" => ObservationQuality::Complete,
        "High" => ObservationQuality::High,
        "Medium" => ObservationQuality::Medium,
        "Low" => ObservationQuality::Low,
        "Poor" => ObservationQuality::Poor,
        _ => ObservationQuality::Unknown,
    }
}

fn parse_analysis_status(s: &str) -> ubundent_core::investigation::AnalysisStatus {
    match s {
        "Pending" => ubundent_core::investigation::AnalysisStatus::Pending,
        "Running" => ubundent_core::investigation::AnalysisStatus::Running,
        "Completed" => ubundent_core::investigation::AnalysisStatus::Completed,
        "Failed" => ubundent_core::investigation::AnalysisStatus::Failed,
        "Stale" => ubundent_core::investigation::AnalysisStatus::Stale,
        _ => ubundent_core::investigation::AnalysisStatus::Pending,
    }
}

fn parse_provenance(s: &str) -> ubundent_core::provenance::Provenance {
    match s {
        "Observed" => ubundent_core::provenance::Provenance::Observed,
        "Inferred" => ubundent_core::provenance::Provenance::Inferred,
        "Manual" => ubundent_core::provenance::Provenance::Manual,
        "Imported" => ubundent_core::provenance::Provenance::Imported,
        _ => ubundent_core::provenance::Provenance::Observed,
    }
}

fn parse_collection_source(s: &str) -> ubundent_core::provenance::CollectionSource {
    match s {
        "procfs" => ubundent_core::provenance::CollectionSource::Procfs,
        "eBPF" => ubundent_core::provenance::CollectionSource::Ebpf,
        "kernel-tracing" => ubundent_core::provenance::CollectionSource::KernelTracing,
        "manual" => ubundent_core::provenance::CollectionSource::Manual,
        "imported" => ubundent_core::provenance::CollectionSource::Imported,
        "synthetic" => ubundent_core::provenance::CollectionSource::Synthetic,
        _ => ubundent_core::provenance::CollectionSource::Procfs,
    }
}

fn parse_confidence(s: &str) -> Option<ubundent_core::provenance::Confidence> {
    match s {
        "Insufficient" => Some(ubundent_core::provenance::Confidence::Insufficient),
        "Weak" => Some(ubundent_core::provenance::Confidence::Weak),
        "Moderate" => Some(ubundent_core::provenance::Confidence::Moderate),
        "Strong" => Some(ubundent_core::provenance::Confidence::Strong),
        "Established" => Some(ubundent_core::provenance::Confidence::Established),
        _ => None,
    }
}

fn parse_event_type(s: &str) -> SqliteResult<EventType> {
    match s {
        "ProcessObserved" => Ok(EventType::ProcessObserved),
        "ProcessStarted" => Ok(EventType::ProcessStarted),
        "ProcessExited" => Ok(EventType::ProcessExited),
        "ProcessDisappeared" => Ok(EventType::ProcessDisappeared),
        "ResourceSnapshot" => Ok(EventType::ResourceSnapshot),
        "CollectionGap" => Ok(EventType::CollectionGap),
        _ => Err(rusqlite::Error::ToSqlConversionFailure(Box::new(
            ubundent_core::CoreError::validation(
                format!("unknown event type: {}", s),
                Some("event_type"),
            ),
        ))),
    }
}

trait ProvenanceMetaExt {
    fn supporting_events_json(&self) -> Option<String>;
}

impl ProvenanceMetaExt for ProvenanceMeta {
    fn supporting_events_json(&self) -> Option<String> {
        if self.supporting_events.is_empty() {
            None
        } else {
            Some(serde_json::to_string(&self.supporting_events).ok()?)
        }
    }
}
