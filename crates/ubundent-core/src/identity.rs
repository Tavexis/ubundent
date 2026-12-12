//! Process and investigation identity types.

use crate::error::{CoreError, CoreResult};
use crate::time::{BootId, MonoTime};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::hash::Hash;
use std::str::FromStr;
use uuid::Uuid;

/// Investigation identifier (UUID v7 - time-ordered).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct InvestigationId(pub Uuid);

impl InvestigationId {
    /// Generate a new time-ordered investigation ID (UUID v7).
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create from existing UUID.
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Parse from string.
    pub fn parse(s: &str) -> CoreResult<Self> {
        Uuid::parse_str(s)
            .map(Self)
            .map_err(|e| CoreError::invalid_id("investigation", format!("{s}: {e}")))
    }

    /// Get inner UUID.
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    /// Get as string.
    pub fn as_str(&self) -> String {
        self.0.to_string()
    }

    /// Get short string (first 8 chars).
    pub fn short(&self) -> String {
        self.0.to_string()[..8].to_string()
    }

    /// Extract timestamp from UUID v7.
    pub fn timestamp(&self) -> Option<DateTime<Utc>> {
        self.0.get_timestamp().map(|ts| {
            let (secs, nanos) = ts.to_unix();
            DateTime::from_timestamp(secs as i64, nanos).unwrap_or_else(Utc::now)
        })
    }
}

impl Default for InvestigationId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for InvestigationId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for InvestigationId {
    type Err = CoreError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// Event identifier (UUID v7 - time-ordered).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EventId(pub Uuid);

impl EventId {
    /// Generate a new time-ordered event ID (UUID v7).
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create from existing UUID.
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Parse from string.
    pub fn parse(s: &str) -> CoreResult<Self> {
        Uuid::parse_str(s)
            .map(Self)
            .map_err(|e| CoreError::invalid_id("event", format!("{s}: {e}")))
    }

    /// Get inner UUID.
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    /// Get as string.
    pub fn as_str(&self) -> String {
        self.0.to_string()
    }

    /// Get short string (first 8 chars).
    pub fn short(&self) -> String {
        self.0.to_string()[..8].to_string()
    }
}

impl Default for EventId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for EventId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for EventId {
    type Err = CoreError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// Relationship identifier (UUID v4 - random).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RelationshipId(pub Uuid);

impl RelationshipId {
    /// Generate a new random relationship ID (UUID v4).
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Create from existing UUID.
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Parse from string.
    pub fn parse(s: &str) -> CoreResult<Self> {
        Uuid::parse_str(s)
            .map(Self)
            .map_err(|e| CoreError::invalid_id("relationship", format!("{s}: {e}")))
    }

    /// Get inner UUID.
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    /// Get as string.
    pub fn as_str(&self) -> String {
        self.0.to_string()
    }
}

impl Default for RelationshipId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for RelationshipId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for RelationshipId {
    type Err = CoreError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// Hypothesis identifier (UUID v4 - random).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HypothesisId(pub Uuid);

impl HypothesisId {
    /// Generate a new random hypothesis ID (UUID v4).
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Create from existing UUID.
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Parse from string.
    pub fn parse(s: &str) -> CoreResult<Self> {
        Uuid::parse_str(s)
            .map(Self)
            .map_err(|e| CoreError::invalid_id("hypothesis", format!("{s}: {e}")))
    }

    /// Get inner UUID.
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    /// Get as string.
    pub fn as_str(&self) -> String {
        self.0.to_string()
    }

    /// Get short string (first 8 chars).
    pub fn short(&self) -> String {
        self.0.to_string()[..8].to_string()
    }
}

impl Default for HypothesisId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for HypothesisId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for HypothesisId {
    type Err = CoreError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// Evidence identifier (UUID v4 - random).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EvidenceId(pub Uuid);

impl EvidenceId {
    /// Generate a new random evidence ID (UUID v4).
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Create from existing UUID.
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Parse from string.
    pub fn parse(s: &str) -> CoreResult<Self> {
        Uuid::parse_str(s)
            .map(Self)
            .map_err(|e| CoreError::invalid_id("evidence", format!("{s}: {e}")))
    }

    /// Get inner UUID.
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    /// Get as string.
    pub fn as_str(&self) -> String {
        self.0.to_string()
    }
}

impl Default for EvidenceId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for EvidenceId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for EvidenceId {
    type Err = CoreError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// Process identifier (PID).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Pid(pub i32);

impl Pid {
    /// Create a new PID.
    pub const fn new(pid: i32) -> Self {
        Self(pid)
    }

    /// Get the current process PID.
    pub fn current() -> Self {
        Self(std::process::id() as i32)
    }

    /// Get inner value.
    pub fn as_raw(&self) -> i32 {
        self.0
    }

    /// Check if this is a valid PID (positive).
    pub fn is_valid(&self) -> bool {
        self.0 > 0
    }
}

impl fmt::Display for Pid {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<i32> for Pid {
    fn from(pid: i32) -> Self {
        Self(pid)
    }
}

impl From<Pid> for i32 {
    fn from(pid: Pid) -> Self {
        pid.0
    }
}

/// Composite process identity.
///
/// Combines PID, process start time, and system boot ID to uniquely
/// identify a process instance across PID reuse.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProcessIdentity {
    /// Process ID.
    pub pid: Pid,
    /// Process start time (monotonic nanoseconds since boot).
    pub start_time: MonoTime,
    /// System boot ID.
    pub boot_id: BootId,
}

impl ProcessIdentity {
    /// Create a new process identity.
    pub fn new(
        pid: Pid,
        start_time: MonoTime,
        boot_id: BootId,
    ) -> Self {
        Self { pid, start_time, boot_id }
    }

    /// Create from raw components.
    pub fn from_raw(
        pid: i32,
        start_time_nanos: u64,
        boot_id: String,
    ) -> CoreResult<Self> {
        if pid <= 0 {
            return Err(CoreError::InvalidProcessIdentity {
                reason: format!("invalid PID: {}", pid),
            });
        }
        Ok(Self {
            pid: Pid::new(pid),
            start_time: MonoTime::from_nanos(start_time_nanos),
            boot_id: BootId::new(boot_id),
        })
    }

    /// Get a unique key for hashing/lookup.
    pub fn key(&self) -> ProcessKey {
        ProcessKey {
            pid: self.pid.0,
            start_time: self.start_time.0,
            boot_id: self.boot_id.0.clone(),
        }
    }

    /// Check if this identity matches another (same process instance).
    pub fn matches(
        &self,
        other: &ProcessIdentity,
    ) -> bool {
        self.pid == other.pid
            && self.start_time == other.start_time
            && self.boot_id == other.boot_id
    }

    /// Get display string.
    pub fn display(&self) -> String {
        format!("{}:{}:{}", self.pid, self.start_time.0, &self.boot_id.0[..8])
    }
}

impl fmt::Display for ProcessIdentity {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.display())
    }
}

/// Hashable process key for use in maps.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProcessKey {
    pub pid: i32,
    pub start_time: u64,
    pub boot_id: String,
}

impl ProcessKey {
    /// Create from process identity.
    pub fn from_identity(identity: &ProcessIdentity) -> Self {
        identity.key()
    }
}

impl fmt::Display for ProcessKey {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}:{}:{}", self.pid, self.start_time, &self.boot_id[..8.min(self.boot_id.len())])
    }
}

/// Node identifier in the relationship graph.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NodeId {
    /// Event node.
    Event(EventId),
    /// Process node.
    Process(ProcessKey),
    /// Investigation node.
    Investigation(InvestigationId),
}

impl NodeId {
    /// Get string representation.
    pub fn as_str(&self) -> String {
        match self {
            NodeId::Event(id) => format!("evt:{}", id),
            NodeId::Process(key) => {
                let boot_short = if key.boot_id.len() >= 8 {
                    &key.boot_id[..8]
                } else {
                    &key.boot_id
                };
                format!("proc:{}:{}:{}", key.pid, key.start_time, boot_short)
            }
            NodeId::Investigation(id) => format!("inv:{}", id),
        }
    }

    /// Get the type name.
    pub fn type_name(&self) -> &'static str {
        match self {
            NodeId::Event(_) => "event",
            NodeId::Process(_) => "process",
            NodeId::Investigation(_) => "investigation",
        }
    }
}

impl fmt::Display for NodeId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl From<EventId> for NodeId {
    fn from(id: EventId) -> Self {
        NodeId::Event(id)
    }
}

impl From<ProcessKey> for NodeId {
    fn from(key: ProcessKey) -> Self {
        NodeId::Process(key)
    }
}

impl From<InvestigationId> for NodeId {
    fn from(id: InvestigationId) -> Self {
        NodeId::Investigation(id)
    }
}

impl From<ProcessIdentity> for NodeId {
    fn from(identity: ProcessIdentity) -> Self {
        NodeId::Process(identity.key())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_investigation_id_generation() {
        let id1 = InvestigationId::new();
        let id2 = InvestigationId::new();
        assert_ne!(id1, id2);
        assert!(id1.timestamp().is_some());
    }

    #[test]
    fn test_investigation_id_parse() {
        let id = InvestigationId::new();
        let s = id.to_string();
        let parsed = InvestigationId::parse(&s).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn test_event_id_generation() {
        let id1 = EventId::new();
        let id2 = EventId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_process_identity() {
        let boot_id = BootId::new("test-boot-id");
        let identity =
            ProcessIdentity::new(Pid::new(1234), MonoTime::from_millis(1000), boot_id.clone());
        assert_eq!(identity.pid.as_raw(), 1234);
        assert_eq!(identity.start_time.as_millis(), 1000);
        assert_eq!(identity.boot_id, boot_id);
    }

    #[test]
    fn test_process_identity_matching() {
        let boot_id = BootId::new("test-boot-id");
        let id1 =
            ProcessIdentity::new(Pid::new(1234), MonoTime::from_millis(1000), boot_id.clone());
        let id2 = ProcessIdentity::new(Pid::new(1234), MonoTime::from_millis(1000), boot_id);
        let id3 = ProcessIdentity::new(
            Pid::new(1234),
            MonoTime::from_millis(2000),
            BootId::new("other-boot"),
        );

        assert!(id1.matches(&id2));
        assert!(!id1.matches(&id3));
    }

    #[test]
    fn test_process_key_hash() {
        let key1 = ProcessKey { pid: 1234, start_time: 1000, boot_id: "boot-1".to_string() };
        let key2 = ProcessKey { pid: 1234, start_time: 1000, boot_id: "boot-1".to_string() };
        let key3 = ProcessKey { pid: 1234, start_time: 2000, boot_id: "boot-1".to_string() };

        assert_eq!(key1, key2);
        assert_ne!(key1, key3);

        let mut set = std::collections::HashSet::new();
        set.insert(key1.clone());
        set.insert(key2);
        set.insert(key3);
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn test_node_id() {
        let evt_id = EventId::new();
        let inv_id = InvestigationId::new();
        let proc_key = ProcessKey { pid: 1234, start_time: 1000, boot_id: "boot-1".to_string() };

        let evt_node = NodeId::Event(evt_id);
        let inv_node = NodeId::Investigation(inv_id);
        let proc_node = NodeId::Process(proc_key.clone());

        assert_eq!(evt_node.type_name(), "event");
        assert_eq!(inv_node.type_name(), "investigation");
        assert_eq!(proc_node.type_name(), "process");

        assert!(evt_node.as_str().starts_with("evt:"));
        assert!(inv_node.as_str().starts_with("inv:"));
        assert!(proc_node.as_str().starts_with("proc:"));
    }

    #[test]
    fn test_pid_validation() {
        assert!(Pid::new(1).is_valid());
        assert!(Pid::new(32767).is_valid());
        assert!(!Pid::new(0).is_valid());
        assert!(!Pid::new(-1).is_valid());
    }
}
