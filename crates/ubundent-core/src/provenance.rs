//! Provenance tracking for events and relationships.
//!
//! Distinguishes between directly observed facts and derived/inferred information.

use crate::identity::EventId;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Provenance of an event or relationship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    /// Directly observed from a collection source.
    Observed,
    /// Inferred by analysis algorithms.
    Inferred,
    /// Manually entered by user.
    Manual,
    /// Imported from external source.
    Imported,
}

impl Provenance {
    /// Check if this is an observed (direct) provenance.
    pub fn is_observed(&self) -> bool {
        matches!(self, Provenance::Observed)
    }

    /// Check if this is inferred (derived) provenance.
    pub fn is_inferred(&self) -> bool {
        matches!(self, Provenance::Inferred)
    }

    /// Get display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            Provenance::Observed => "Observed",
            Provenance::Inferred => "Inferred",
            Provenance::Manual => "Manual",
            Provenance::Imported => "Imported",
        }
    }
}

impl fmt::Display for Provenance {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

impl Default for Provenance {
    fn default() -> Self {
        Provenance::Observed
    }
}

/// Collection source for observed events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectionSource {
    /// Linux /proc filesystem polling.
    Procfs,
    /// eBPF-based collection (future).
    Ebpf,
    /// Kernel tracing (future).
    KernelTracing,
    /// Manual entry.
    Manual,
    /// Imported from file.
    Imported,
    /// Synthetic/generated for testing.
    Synthetic,
}

impl CollectionSource {
    /// Get display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            CollectionSource::Procfs => "procfs",
            CollectionSource::Ebpf => "eBPF",
            CollectionSource::KernelTracing => "kernel-tracing",
            CollectionSource::Manual => "manual",
            CollectionSource::Imported => "imported",
            CollectionSource::Synthetic => "synthetic",
        }
    }

    /// Check if this source requires elevated privileges.
    pub fn requires_privileges(&self) -> bool {
        matches!(self, CollectionSource::Ebpf | CollectionSource::KernelTracing)
    }
}

impl fmt::Display for CollectionSource {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

impl Default for CollectionSource {
    fn default() -> Self {
        CollectionSource::Procfs
    }
}

/// Observation quality assessment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservationQuality {
    /// Complete observation, no gaps.
    Complete,
    /// Minor gaps, mostly complete.
    High,
    /// Some gaps, generally reliable.
    Medium,
    /// Significant gaps, limited reliability.
    Low,
    /// Severe gaps, unreliable.
    Poor,
    /// Unknown quality (not assessed).
    Unknown,
}

impl ObservationQuality {
    /// Get display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            ObservationQuality::Complete => "Complete",
            ObservationQuality::High => "High",
            ObservationQuality::Medium => "Medium",
            ObservationQuality::Low => "Low",
            ObservationQuality::Poor => "Poor",
            ObservationQuality::Unknown => "Unknown",
        }
    }

    /// Get numeric score (0-100).
    pub fn score(&self) -> u8 {
        match self {
            ObservationQuality::Complete => 100,
            ObservationQuality::High => 80,
            ObservationQuality::Medium => 60,
            ObservationQuality::Low => 40,
            ObservationQuality::Poor => 20,
            ObservationQuality::Unknown => 0,
        }
    }
}

impl fmt::Display for ObservationQuality {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

impl Default for ObservationQuality {
    fn default() -> Self {
        ObservationQuality::Unknown
    }
}

/// Provenance metadata for events and relationships.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceMeta {
    /// Provenance type.
    pub provenance: Provenance,
    /// Collection source (for observed events).
    pub source: Option<CollectionSource>,
    /// Algorithm version that created this (for inferred).
    pub algorithm_version: Option<String>,
    /// Supporting event IDs (for inferred).
    pub supporting_events: Vec<EventId>,
    /// Confidence level (for inferred).
    pub confidence: Option<Confidence>,
    /// Timestamp when this provenance was recorded.
    pub recorded_at: chrono::DateTime<chrono::Utc>,
}

impl ProvenanceMeta {
    /// Create observed provenance.
    pub fn observed(source: CollectionSource) -> Self {
        Self {
            provenance: Provenance::Observed,
            source: Some(source),
            algorithm_version: None,
            supporting_events: Vec::new(),
            confidence: None,
            recorded_at: chrono::Utc::now(),
        }
    }

    /// Create inferred provenance.
    pub fn inferred(
        algorithm_version: String,
        supporting_events: Vec<EventId>,
        confidence: Confidence,
    ) -> Self {
        Self {
            provenance: Provenance::Inferred,
            source: None,
            algorithm_version: Some(algorithm_version),
            supporting_events,
            confidence: Some(confidence),
            recorded_at: chrono::Utc::now(),
        }
    }

    /// Create manual provenance.
    pub fn manual() -> Self {
        Self {
            provenance: Provenance::Manual,
            source: None,
            algorithm_version: None,
            supporting_events: Vec::new(),
            confidence: None,
            recorded_at: chrono::Utc::now(),
        }
    }

    /// Create imported provenance.
    pub fn imported() -> Self {
        Self {
            provenance: Provenance::Imported,
            source: None,
            algorithm_version: None,
            supporting_events: Vec::new(),
            confidence: None,
            recorded_at: chrono::Utc::now(),
        }
    }

    /// Check if this is directly observed.
    pub fn is_observed(&self) -> bool {
        self.provenance.is_observed()
    }

    /// Check if this is inferred.
    pub fn is_inferred(&self) -> bool {
        self.provenance.is_inferred()
    }
}

impl Default for ProvenanceMeta {
    fn default() -> Self {
        Self::observed(CollectionSource::Procfs)
    }
}

/// Confidence classification for hypotheses and relationships.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// Insufficient evidence to form a conclusion.
    Insufficient,
    /// Weak support, significant uncertainty.
    Weak,
    /// Moderate support, some uncertainty.
    Moderate,
    /// Strong support, low uncertainty.
    Strong,
    /// Established relationship (not necessarily causal).
    Established,
}

impl Confidence {
    /// Get display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            Confidence::Insufficient => "Insufficient Evidence",
            Confidence::Weak => "Weak Support",
            Confidence::Moderate => "Moderate Support",
            Confidence::Strong => "Strong Support",
            Confidence::Established => "Established Relationship",
        }
    }

    /// Get short display name.
    pub fn short_name(&self) -> &'static str {
        match self {
            Confidence::Insufficient => "Insufficient",
            Confidence::Weak => "Weak",
            Confidence::Moderate => "Moderate",
            Confidence::Strong => "Strong",
            Confidence::Established => "Established",
        }
    }

    /// Get numeric score (0-100).
    pub fn score(&self) -> u8 {
        match self {
            Confidence::Insufficient => 0,
            Confidence::Weak => 25,
            Confidence::Moderate => 50,
            Confidence::Strong => 75,
            Confidence::Established => 90,
        }
    }

    /// Check if this confidence level indicates a positive finding.
    pub fn is_positive(&self) -> bool {
        matches!(self, Confidence::Moderate | Confidence::Strong | Confidence::Established)
    }
}

impl fmt::Display for Confidence {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

impl Default for Confidence {
    fn default() -> Self {
        Confidence::Insufficient
    }
}

/// Evidence reference linking to supporting events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvidenceRef {
    /// Referenced event ID.
    pub event_id: EventId,
    /// Role of this evidence.
    pub role: EvidenceRole,
    /// Weight of this evidence (0.0 - 1.0).
    pub weight: f32,
}

impl EvidenceRef {
    /// Create a new evidence reference.
    pub fn new(
        event_id: EventId,
        role: EvidenceRole,
        weight: f32,
    ) -> Self {
        Self { event_id, role, weight: weight.clamp(0.0, 1.0) }
    }

    /// Create supporting evidence.
    pub fn supports(
        event_id: EventId,
        weight: f32,
    ) -> Self {
        Self::new(event_id, EvidenceRole::Supports, weight)
    }

    /// Create contradicting evidence.
    pub fn contradicts(
        event_id: EventId,
        weight: f32,
    ) -> Self {
        Self::new(event_id, EvidenceRole::Contradicts, weight)
    }

    /// Create contextual evidence.
    pub fn context(
        event_id: EventId,
        weight: f32,
    ) -> Self {
        Self::new(event_id, EvidenceRole::Context, weight)
    }
}

/// Role of evidence in a hypothesis or relationship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceRole {
    /// Supports the hypothesis/relationship.
    Supports,
    /// Contradicts the hypothesis/relationship.
    Contradicts,
    /// Provides context but neither supports nor contradicts.
    Context,
}

impl EvidenceRole {
    /// Get display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            EvidenceRole::Supports => "Supports",
            EvidenceRole::Contradicts => "Contradicts",
            EvidenceRole::Context => "Context",
        }
    }
}

impl fmt::Display for EvidenceRole {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provenance() {
        assert!(Provenance::Observed.is_observed());
        assert!(!Provenance::Observed.is_inferred());
        assert!(Provenance::Inferred.is_inferred());
        assert!(!Provenance::Inferred.is_observed());
    }

    #[test]
    fn test_collection_source() {
        assert!(!CollectionSource::Procfs.requires_privileges());
        assert!(CollectionSource::Ebpf.requires_privileges());
        assert!(CollectionSource::KernelTracing.requires_privileges());
    }

    #[test]
    fn test_observation_quality() {
        assert_eq!(ObservationQuality::Complete.score(), 100);
        assert_eq!(ObservationQuality::High.score(), 80);
        assert_eq!(ObservationQuality::Medium.score(), 60);
        assert_eq!(ObservationQuality::Low.score(), 40);
        assert_eq!(ObservationQuality::Poor.score(), 20);
        assert_eq!(ObservationQuality::Unknown.score(), 0);
    }

    #[test]
    fn test_provenance_meta() {
        let meta = ProvenanceMeta::observed(CollectionSource::Procfs);
        assert!(meta.is_observed());
        assert!(!meta.is_inferred());

        let event_id = EventId::new();
        let meta =
            ProvenanceMeta::inferred("1.0.0".to_string(), vec![event_id], Confidence::Moderate);
        assert!(!meta.is_observed());
        assert!(meta.is_inferred());
        assert_eq!(meta.algorithm_version, Some("1.0.0".to_string()));
        assert_eq!(meta.supporting_events.len(), 1);
        assert_eq!(meta.confidence, Some(Confidence::Moderate));
    }

    #[test]
    fn test_confidence() {
        assert!(!Confidence::Insufficient.is_positive());
        assert!(!Confidence::Weak.is_positive());
        assert!(Confidence::Moderate.is_positive());
        assert!(Confidence::Strong.is_positive());
        assert!(Confidence::Established.is_positive());
    }

    #[test]
    fn test_evidence_ref() {
        let event_id = EventId::new();
        let ref1 = EvidenceRef::supports(event_id, 0.8);
        assert_eq!(ref1.role, EvidenceRole::Supports);
        assert_eq!(ref1.weight, 0.8);

        let ref2 = EvidenceRef::contradicts(event_id, 0.6);
        assert_eq!(ref2.role, EvidenceRole::Contradicts);
        assert_eq!(ref2.weight, 0.6);

        // Test clamping
        let ref3 = EvidenceRef::supports(event_id, 1.5);
        assert_eq!(ref3.weight, 1.0);

        let ref4 = EvidenceRef::supports(event_id, -0.5);
        assert_eq!(ref4.weight, 0.0);
    }
}
