//! Relationship types for the event/process graph.

use crate::identity::{NodeId, RelationshipId};
use crate::provenance::{Confidence, Provenance};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Relationship type between nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    /// Parent-child process relationship.
    ParentChild,
    /// Process forked another process.
    Forked,
    /// Process executed another process.
    Executed,
    /// Process signaled another process.
    Signaled,
    /// Process waited for another process.
    WaitedFor,
    /// Processes shared a resource (file, socket, etc.).
    SharedResource,
    /// Temporal precedence (A happened before B).
    TemporalPrecedence,
    /// Possible causal relationship (weak evidence).
    PossibleCause,
    /// Strong causal relationship (strong evidence).
    Causal,
    /// Correlation without established causation.
    Correlated,
    /// Custom/other relationship type.
    Other,
}

impl RelationshipType {
    /// Get display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            RelationshipType::ParentChild => "Parent-Child",
            RelationshipType::Forked => "Forked",
            RelationshipType::Executed => "Executed",
            RelationshipType::Signaled => "Signaled",
            RelationshipType::WaitedFor => "Waited For",
            RelationshipType::SharedResource => "Shared Resource",
            RelationshipType::TemporalPrecedence => "Temporal Precedence",
            RelationshipType::PossibleCause => "Possible Cause",
            RelationshipType::Causal => "Causal",
            RelationshipType::Correlated => "Correlated",
            RelationshipType::Other => "Other",
        }
    }

    /// Check if this is a direct process relationship.
    pub fn is_process_relationship(&self) -> bool {
        matches!(
            self,
            RelationshipType::ParentChild
                | RelationshipType::Forked
                | RelationshipType::Executed
                | RelationshipType::Signaled
                | RelationshipType::WaitedFor
        )
    }

    /// Check if this implies temporal ordering.
    pub fn implies_temporal_order(&self) -> bool {
        matches!(
            self,
            RelationshipType::ParentChild
                | RelationshipType::Forked
                | RelationshipType::Executed
                | RelationshipType::Signaled
                | RelationshipType::WaitedFor
                | RelationshipType::TemporalPrecedence
                | RelationshipType::PossibleCause
                | RelationshipType::Causal
        )
    }
}

impl fmt::Display for RelationshipType {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

impl Default for RelationshipType {
    fn default() -> Self {
        RelationshipType::Other
    }
}

/// Evidence reference for a relationship.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelationshipEvidence {
    /// Supporting event ID.
    pub event_id: crate::identity::EventId,
    /// Role of this evidence.
    pub role: crate::provenance::EvidenceRole,
    /// Weight of this evidence (0.0 - 1.0).
    pub weight: f32,
}

impl RelationshipEvidence {
    /// Create new relationship evidence.
    pub fn new(
        event_id: crate::identity::EventId,
        role: crate::provenance::EvidenceRole,
        weight: f32,
    ) -> Self {
        Self { event_id, role, weight: weight.clamp(0.0, 1.0) }
    }
}

/// Complete relationship between two nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relationship {
    /// Unique relationship ID.
    pub id: RelationshipId,
    /// Investigation this relationship belongs to.
    pub investigation_id: crate::identity::InvestigationId,
    /// Source node.
    pub source: NodeId,
    /// Target node.
    pub target: NodeId,
    /// Relationship type.
    pub rel_type: RelationshipType,
    /// Evidence supporting this relationship.
    pub evidence: Vec<RelationshipEvidence>,
    /// Provenance of this relationship.
    pub provenance: Provenance,
    /// Algorithm version that created this relationship.
    pub algorithm_version: String,
    /// Confidence in this relationship.
    pub confidence: Confidence,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Relationship {
    /// Create a new relationship.
    pub fn new(
        investigation_id: crate::identity::InvestigationId,
        source: NodeId,
        target: NodeId,
        rel_type: RelationshipType,
        evidence: Vec<RelationshipEvidence>,
        provenance: Provenance,
        algorithm_version: String,
        confidence: Confidence,
    ) -> Self {
        Self {
            id: RelationshipId::new(),
            investigation_id,
            source,
            target,
            rel_type,
            evidence,
            provenance,
            algorithm_version,
            confidence,
            created_at: chrono::Utc::now(),
        }
    }

    /// Get short description for display.
    pub fn short_description(&self) -> String {
        format!("{} -> {} ({})", self.source, self.target, self.rel_type)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_relationship_type() {
        assert!(RelationshipType::ParentChild.is_process_relationship());
        assert!(RelationshipType::Forked.is_process_relationship());
        assert!(!RelationshipType::Correlated.is_process_relationship());

        assert!(RelationshipType::ParentChild.implies_temporal_order());
        assert!(RelationshipType::Causal.implies_temporal_order());
        assert!(!RelationshipType::Correlated.implies_temporal_order());
    }

    #[test]
    fn test_relationship_creation() {
        let inv_id = crate::identity::InvestigationId::new();
        let source = crate::identity::NodeId::Event(crate::identity::EventId::new());
        let target = crate::identity::NodeId::Event(crate::identity::EventId::new());

        let rel = Relationship::new(
            inv_id,
            source.clone(),
            target.clone(),
            RelationshipType::ParentChild,
            vec![],
            Provenance::Observed,
            "1.0.0".to_string(),
            Confidence::Moderate,
        );

        assert_eq!(rel.rel_type, RelationshipType::ParentChild);
        assert_eq!(rel.provenance, Provenance::Observed);
        assert_eq!(rel.confidence, Confidence::Moderate);
    }

    #[test]
    fn test_relationship_evidence() {
        let event_id = crate::identity::EventId::new();
        let evidence =
            RelationshipEvidence::new(event_id, crate::provenance::EvidenceRole::Supports, 0.8);
        assert_eq!(evidence.weight, 0.8);

        // Test clamping
        let evidence2 =
            RelationshipEvidence::new(event_id, crate::provenance::EvidenceRole::Supports, 1.5);
        assert_eq!(evidence2.weight, 1.0);

        let evidence3 =
            RelationshipEvidence::new(event_id, crate::provenance::EvidenceRole::Supports, -0.5);
        assert_eq!(evidence3.weight, 0.0);
    }
}
