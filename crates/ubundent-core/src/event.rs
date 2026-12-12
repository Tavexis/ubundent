//! Event definitions for UBUNDENT.
//!
//! Strongly-typed event model with structured payloads and versioning.

use crate::error::{CoreError, CoreResult};
use crate::identity::{EventId, InvestigationId, ProcessIdentity};
use crate::provenance::{CollectionSource, ProvenanceMeta};
use crate::time::{MonoTime, WallTime};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

/// Event schema version.
pub const EVENT_SCHEMA_VERSION: u32 = 1;

/// Event type discriminant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    /// Process observed during periodic scan.
    ProcessObserved,
    /// New process started.
    ProcessStarted,
    /// Process exited normally.
    ProcessExited,
    /// Process disappeared between scans.
    ProcessDisappeared,
    /// Periodic resource snapshot.
    ResourceSnapshot,
    /// Collection gap detected.
    CollectionGap,
}

impl EventType {
    /// Get all event types.
    pub fn all() -> &'static [EventType] {
        &[
            EventType::ProcessObserved,
            EventType::ProcessStarted,
            EventType::ProcessExited,
            EventType::ProcessDisappeared,
            EventType::ResourceSnapshot,
            EventType::CollectionGap,
        ]
    }

    /// Get display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            EventType::ProcessObserved => "Process Observed",
            EventType::ProcessStarted => "Process Started",
            EventType::ProcessExited => "Process Exited",
            EventType::ProcessDisappeared => "Process Disappeared",
            EventType::ResourceSnapshot => "Resource Snapshot",
            EventType::CollectionGap => "Collection Gap",
        }
    }

    /// Get short name.
    pub fn short_name(&self) -> &'static str {
        match self {
            EventType::ProcessObserved => "OBS",
            EventType::ProcessStarted => "START",
            EventType::ProcessExited => "EXIT",
            EventType::ProcessDisappeared => "GONE",
            EventType::ResourceSnapshot => "SNAP",
            EventType::CollectionGap => "GAP",
        }
    }
}

impl fmt::Display for EventType {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// Process state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProcessState {
    Running,
    Sleeping,
    DiskSleep,
    Stopped,
    TracingStop,
    Zombie,
    Dead,
    Wakekill,
    Waking,
    Parked,
    Unknown,
}

impl ProcessState {
    /// Parse from /proc/<pid>/stat state character.
    pub fn from_char(c: char) -> Self {
        match c {
            'R' => ProcessState::Running,
            'S' => ProcessState::Sleeping,
            'D' => ProcessState::DiskSleep,
            'T' => ProcessState::Stopped,
            't' => ProcessState::TracingStop,
            'Z' => ProcessState::Zombie,
            'X' => ProcessState::Dead,
            'K' => ProcessState::Wakekill,
            'W' => ProcessState::Waking,
            'P' => ProcessState::Parked,
            _ => ProcessState::Unknown,
        }
    }

    /// Get state character.
    pub fn as_char(&self) -> char {
        match self {
            ProcessState::Running => 'R',
            ProcessState::Sleeping => 'S',
            ProcessState::DiskSleep => 'D',
            ProcessState::Stopped => 'T',
            ProcessState::TracingStop => 't',
            ProcessState::Zombie => 'Z',
            ProcessState::Dead => 'X',
            ProcessState::Wakekill => 'K',
            ProcessState::Waking => 'W',
            ProcessState::Parked => 'P',
            ProcessState::Unknown => '?',
        }
    }

    /// Check if process is alive (not zombie/dead).
    pub fn is_alive(&self) -> bool {
        !matches!(self, ProcessState::Zombie | ProcessState::Dead)
    }
}

impl fmt::Display for ProcessState {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.as_char())
    }
}

/// Resource usage snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ResourceSnapshot {
    /// CPU usage percentage (0.0 - 100.0 * num_cpus).
    pub cpu_percent: f32,
    /// Resident Set Size (bytes).
    pub rss_bytes: u64,
    /// Virtual Memory Size (bytes).
    pub vms_bytes: u64,
    /// Number of open file descriptors.
    pub fd_count: u32,
    /// Number of threads.
    pub thread_count: u32,
    /// Voluntary context switches.
    pub voluntary_ctxt_switches: u64,
    /// Non-voluntary context switches.
    pub nonvoluntary_ctxt_switches: u64,
    /// Read bytes (I/O).
    pub read_bytes: u64,
    /// Write bytes (I/O).
    pub write_bytes: u64,
    /// Read syscalls.
    pub read_syscalls: u64,
    /// Write syscalls.
    pub write_syscalls: u64,
}

impl ResourceSnapshot {
    /// Create empty snapshot.
    pub fn empty() -> Self {
        Self::default()
    }

    /// Check if snapshot has meaningful data.
    pub fn has_data(&self) -> bool {
        self.rss_bytes > 0 || self.cpu_percent > 0.0 || self.fd_count > 0 || self.thread_count > 0
    }
}

/// Process information (for ProcessStarted events).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessInfo {
    /// Process ID.
    pub pid: i32,
    /// Parent process ID.
    pub ppid: Option<i32>,
    /// Process name (from comm).
    pub name: String,
    /// Command line arguments.
    pub cmdline: Vec<String>,
    /// Current working directory.
    pub cwd: Option<String>,
    /// Environment variables (filtered/redacted).
    pub env: HashMap<String, String>,
    /// User ID.
    pub uid: Option<u32>,
    /// Group ID.
    pub gid: Option<u32>,
    /// Process start time (monotonic).
    pub start_time: MonoTime,
    /// Process state.
    pub state: ProcessState,
}

impl ProcessInfo {
    /// Create new process info.
    pub fn new(
        pid: i32,
        name: String,
        cmdline: Vec<String>,
        start_time: MonoTime,
    ) -> Self {
        Self {
            pid,
            ppid: None,
            name,
            cmdline,
            cwd: None,
            env: HashMap::new(),
            uid: None,
            gid: None,
            start_time,
            state: ProcessState::Running,
        }
    }
}

/// Exit status information.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExitStatus {
    /// Exited with code.
    Exited(i32),
    /// Killed by signal.
    Signaled(i32),
    /// Stopped by signal.
    Stopped(i32),
    /// Continued after stop.
    Continued,
    /// Unknown/other.
    Unknown,
}

impl ExitStatus {
    /// Check if exit indicates success (code 0).
    pub fn is_success(&self) -> bool {
        matches!(self, ExitStatus::Exited(0))
    }

    /// Get exit code if exited normally.
    pub fn code(&self) -> Option<i32> {
        match self {
            ExitStatus::Exited(code) => Some(*code),
            _ => None,
        }
    }

    /// Get signal if signaled.
    pub fn signal(&self) -> Option<i32> {
        match self {
            ExitStatus::Signaled(sig) | ExitStatus::Stopped(sig) => Some(*sig),
            _ => None,
        }
    }
}

impl fmt::Display for ExitStatus {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            ExitStatus::Exited(code) => write!(f, "exit({})", code),
            ExitStatus::Signaled(sig) => write!(f, "signal({})", sig),
            ExitStatus::Stopped(sig) => write!(f, "stopped({})", sig),
            ExitStatus::Continued => write!(f, "continued"),
            ExitStatus::Unknown => write!(f, "unknown"),
        }
    }
}

/// Collection gap information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollectionGap {
    /// Gap duration (nanoseconds).
    pub duration_nanos: u64,
    /// Gap start (monotonic).
    pub start_mono: MonoTime,
    /// Gap end (monotonic).
    pub end_mono: MonoTime,
    /// Reason for gap.
    pub reason: GapReason,
    /// Number of missed polls (estimated).
    pub missed_polls: u32,
}

/// Reason for collection gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GapReason {
    /// Collector was not running.
    CollectorStopped,
    /// Poll interval too long.
    PollInterval,
    /// System clock jump.
    ClockJump,
    /// Permission denied reading procfs.
    PermissionDenied,
    /// Procfs read error.
    ProcfsError,
    /// High system load delayed collection.
    HighLoad,
    /// Unknown reason.
    Unknown,
}

impl GapReason {
    /// Get display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            GapReason::CollectorStopped => "Collector Stopped",
            GapReason::PollInterval => "Poll Interval",
            GapReason::ClockJump => "Clock Jump",
            GapReason::PermissionDenied => "Permission Denied",
            GapReason::ProcfsError => "Procfs Error",
            GapReason::HighLoad => "High Load",
            GapReason::Unknown => "Unknown",
        }
    }
}

impl fmt::Display for GapReason {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// Event payload (discriminated union).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum EventPayload {
    /// Process observed during scan.
    ProcessObserved {
        /// Process information.
        info: ProcessInfo,
        /// Resource snapshot.
        resources: ResourceSnapshot,
    },
    /// Process started.
    ProcessStarted {
        /// Process information.
        info: ProcessInfo,
    },
    /// Process exited.
    ProcessExited {
        /// Process identity.
        identity: ProcessIdentity,
        /// Exit status.
        status: ExitStatus,
        /// Final resource usage.
        resources: ResourceSnapshot,
        /// Process lifetime (nanoseconds).
        lifetime_nanos: u64,
    },
    /// Process disappeared.
    ProcessDisappeared {
        /// Process identity.
        identity: ProcessIdentity,
        /// Last known state.
        last_state: ProcessState,
        /// Last known resources.
        last_resources: ResourceSnapshot,
        /// Time since last seen (nanoseconds).
        time_since_last_seen_nanos: u64,
    },
    /// Resource snapshot.
    ResourceSnapshot {
        /// Process identity.
        identity: ProcessIdentity,
        /// Resource snapshot.
        resources: ResourceSnapshot,
    },
    /// Collection gap.
    CollectionGap {
        /// Gap information.
        gap: CollectionGap,
    },
}

impl EventPayload {
    /// Get the event type for this payload.
    pub fn event_type(&self) -> EventType {
        match self {
            EventPayload::ProcessObserved { .. } => EventType::ProcessObserved,
            EventPayload::ProcessStarted { .. } => EventType::ProcessStarted,
            EventPayload::ProcessExited { .. } => EventType::ProcessExited,
            EventPayload::ProcessDisappeared { .. } => EventType::ProcessDisappeared,
            EventPayload::ResourceSnapshot { .. } => EventType::ResourceSnapshot,
            EventPayload::CollectionGap { .. } => EventType::CollectionGap,
        }
    }

    /// Get process identity if present.
    pub fn process_identity(&self) -> Option<ProcessIdentity> {
        match self {
            EventPayload::ProcessObserved { info, .. } => Some(ProcessIdentity::new(
                crate::identity::Pid::new(info.pid),
                info.start_time,
                crate::time::BootId::current().unwrap_or_default(),
            )),
            EventPayload::ProcessStarted { info } => Some(ProcessIdentity::new(
                crate::identity::Pid::new(info.pid),
                info.start_time,
                crate::time::BootId::current().unwrap_or_default(),
            )),
            EventPayload::ProcessExited { identity, .. } => Some(identity.clone()),
            EventPayload::ProcessDisappeared { identity, .. } => Some(identity.clone()),
            EventPayload::ResourceSnapshot { identity, .. } => Some(identity.clone()),
            EventPayload::CollectionGap { .. } => None,
        }
    }

    /// Get a short description for display.
    pub fn short_description(&self) -> String {
        match self {
            EventPayload::ProcessObserved { info, .. } => {
                format!("PID {} ({}) observed", info.pid, info.name)
            }
            EventPayload::ProcessStarted { info } => {
                format!("PID {} ({}) started: {}", info.pid, info.name, info.cmdline.join(" "))
            }
            EventPayload::ProcessExited { identity, status, .. } => {
                format!("PID {} exited: {}", identity.pid, status)
            }
            EventPayload::ProcessDisappeared { identity, last_state, .. } => {
                format!("PID {} disappeared (last state: {})", identity.pid, last_state)
            }
            EventPayload::ResourceSnapshot { identity, resources } => {
                format!(
                    "PID {} snapshot: RSS={}MB CPU={:.1}%",
                    identity.pid,
                    resources.rss_bytes / 1_048_576,
                    resources.cpu_percent
                )
            }
            EventPayload::CollectionGap { gap } => {
                format!("Collection gap: {} ({:.1}s)", gap.reason, gap.duration_nanos as f64 / 1e9)
            }
        }
    }
}

/// Complete event structure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Unique event ID.
    pub id: EventId,
    /// Investigation this event belongs to.
    pub investigation_id: InvestigationId,
    /// Event type.
    pub event_type: EventType,
    /// Wall-clock timestamp.
    pub timestamp_wall: WallTime,
    /// Monotonic timestamp.
    pub timestamp_mono: MonoTime,
    /// Process identity (if applicable).
    pub process: Option<ProcessIdentity>,
    /// Collection source.
    pub source: CollectionSource,
    /// Event payload.
    pub payload: EventPayload,
    /// Schema version.
    pub schema_version: u32,
    /// Provenance metadata.
    pub provenance: ProvenanceMeta,
}

impl Event {
    /// Create a new event.
    pub fn new(
        investigation_id: InvestigationId,
        payload: EventPayload,
        source: CollectionSource,
        timestamp_wall: WallTime,
        timestamp_mono: MonoTime,
        provenance: ProvenanceMeta,
    ) -> Self {
        let event_type = payload.event_type();
        let process = payload.process_identity();

        Self {
            id: EventId::new(),
            investigation_id,
            event_type,
            timestamp_wall,
            timestamp_mono,
            process,
            source,
            payload,
            schema_version: EVENT_SCHEMA_VERSION,
            provenance,
        }
    }

    /// Create an observed event.
    pub fn observed(
        investigation_id: InvestigationId,
        payload: EventPayload,
        source: CollectionSource,
    ) -> CoreResult<Self> {
        let dual_ts = crate::time::DualTimestamp::now()?;
        Ok(Self::new(
            investigation_id,
            payload,
            source,
            dual_ts.wall,
            dual_ts.mono,
            ProvenanceMeta::observed(source),
        ))
    }

    /// Create an inferred event.
    pub fn inferred(
        investigation_id: InvestigationId,
        payload: EventPayload,
        algorithm_version: String,
        supporting_events: Vec<EventId>,
        confidence: crate::provenance::Confidence,
    ) -> Self {
        let dual_ts =
            crate::time::DualTimestamp::now().unwrap_or_else(|_| crate::time::DualTimestamp {
                wall: WallTime::now(),
                mono: MonoTime::now(),
                boot_id: crate::time::BootId::new("unknown"),
            });

        Self::new(
            investigation_id,
            payload,
            CollectionSource::Synthetic,
            dual_ts.wall,
            dual_ts.mono,
            ProvenanceMeta::inferred(algorithm_version, supporting_events, confidence),
        )
    }

    /// Get short description for display.
    pub fn short_description(&self) -> String {
        self.payload.short_description()
    }

    /// Check if this event is directly observed.
    pub fn is_observed(&self) -> bool {
        self.provenance.is_observed()
    }

    /// Check if this event is inferred.
    pub fn is_inferred(&self) -> bool {
        self.provenance.is_inferred()
    }

    /// Validate event integrity.
    pub fn validate(&self) -> CoreResult<()> {
        // Check required fields
        if self.investigation_id.as_uuid().is_nil() {
            return Err(CoreError::validation(
                "investigation_id cannot be nil",
                Some("investigation_id"),
            ));
        }
        if self.id.as_uuid().is_nil() {
            return Err(CoreError::validation("event id cannot be nil", Some("id")));
        }
        if self.schema_version == 0 {
            return Err(CoreError::validation(
                "schema_version must be > 0",
                Some("schema_version"),
            ));
        }
        if !self.timestamp_mono.is_valid() {
            return Err(CoreError::validation(
                "timestamp_mono must be valid",
                Some("timestamp_mono"),
            ));
        }

        // Validate payload-specific fields
        match &self.payload {
            EventPayload::ProcessObserved { info, .. } | EventPayload::ProcessStarted { info } => {
                if info.pid <= 0 {
                    return Err(CoreError::validation("invalid PID in process info", Some("pid")));
                }
            }
            EventPayload::ProcessExited { identity, .. }
            | EventPayload::ProcessDisappeared { identity, .. }
            | EventPayload::ResourceSnapshot { identity, .. } => {
                if identity.pid.as_raw() <= 0 {
                    return Err(CoreError::validation(
                        "invalid PID in process identity",
                        Some("pid"),
                    ));
                }
            }
            EventPayload::CollectionGap { gap } => {
                if gap.duration_nanos == 0 {
                    return Err(CoreError::validation(
                        "gap duration must be > 0",
                        Some("duration_nanos"),
                    ));
                }
            }
        }

        Ok(())
    }
}

impl fmt::Display for Event {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(
            f,
            "[{}] {} {} - {}",
            self.event_type.short_name(),
            self.timestamp_wall.to_rfc3339(),
            self.id.short(),
            self.short_description()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::InvestigationId;

    #[test]
    fn test_event_creation() {
        let inv_id = InvestigationId::new();
        let payload = EventPayload::ProcessStarted {
            info: ProcessInfo::new(
                1234,
                "test".to_string(),
                vec!["test".to_string()],
                MonoTime::from_millis(1000),
            ),
        };
        let event = Event::observed(inv_id, payload, CollectionSource::Procfs).unwrap();

        assert_eq!(event.event_type, EventType::ProcessStarted);
        assert!(event.is_observed());
        assert!(!event.is_inferred());
        assert_eq!(event.schema_version, EVENT_SCHEMA_VERSION);
    }

    #[test]
    fn test_event_validation() {
        let inv_id = InvestigationId::new();
        let payload = EventPayload::ProcessStarted {
            info: ProcessInfo::new(
                1234,
                "test".to_string(),
                vec!["test".to_string()],
                MonoTime::from_millis(1000),
            ),
        };
        let event = Event::observed(inv_id, payload, CollectionSource::Procfs).unwrap();
        assert!(event.validate().is_ok());
    }

    #[test]
    fn test_event_validation_fails_on_zero_pid() {
        let inv_id = InvestigationId::new();
        let payload = EventPayload::ProcessStarted {
            info: ProcessInfo::new(
                0,
                "test".to_string(),
                vec!["test".to_string()],
                MonoTime::from_millis(1000),
            ),
        };
        let event = Event::observed(inv_id, payload, CollectionSource::Procfs).unwrap();
        assert!(event.validate().is_err());
    }

    #[test]
    fn test_process_state_parsing() {
        assert_eq!(ProcessState::from_char('R'), ProcessState::Running);
        assert_eq!(ProcessState::from_char('S'), ProcessState::Sleeping);
        assert_eq!(ProcessState::from_char('Z'), ProcessState::Zombie);
        assert_eq!(ProcessState::from_char('?'), ProcessState::Unknown);
    }

    #[test]
    fn test_process_state_alive() {
        assert!(ProcessState::Running.is_alive());
        assert!(ProcessState::Sleeping.is_alive());
        assert!(!ProcessState::Zombie.is_alive());
        assert!(!ProcessState::Dead.is_alive());
    }

    #[test]
    fn test_exit_status() {
        assert!(ExitStatus::Exited(0).is_success());
        assert!(!ExitStatus::Exited(1).is_success());
        assert!(!ExitStatus::Signaled(9).is_success());
        assert_eq!(ExitStatus::Exited(42).code(), Some(42));
        assert_eq!(ExitStatus::Signaled(9).signal(), Some(9));
    }

    #[test]
    fn test_resource_snapshot() {
        let snap =
            ResourceSnapshot { cpu_percent: 50.0, rss_bytes: 100_000_000, ..Default::default() };
        assert!(snap.has_data());

        let empty = ResourceSnapshot::empty();
        assert!(!empty.has_data());
    }

    #[test]
    fn test_event_payload_short_description() {
        let payload = EventPayload::ProcessStarted {
            info: ProcessInfo::new(
                1234,
                "myapp".to_string(),
                vec!["myapp".to_string(), "--flag".to_string()],
                MonoTime::from_millis(1000),
            ),
        };
        let desc = payload.short_description();
        assert!(desc.contains("1234"));
        assert!(desc.contains("myapp"));
        assert!(desc.contains("--flag"));
    }
}
