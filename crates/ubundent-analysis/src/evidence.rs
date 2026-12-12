//! Evidence evaluation and weighting.

use std::collections::HashMap;
use ubundent_core::{
    Confidence, CoreResult, Event, EventId, EvidenceRef, EvidenceRole, Hypothesis,
};

/// Evidence evaluator for hypotheses.
pub struct EvidenceEvaluator {
    events: HashMap<EventId, Event>,
}

impl EvidenceEvaluator {
    /// Create a new evidence evaluator.
    pub fn new(events: Vec<Event>) -> Self {
        let mut map = HashMap::new();
        for event in events {
            map.insert(event.id, event);
        }
        Self { events: map }
    }

    /// Evaluate a hypothesis against all available evidence.
    pub fn evaluate(
        &self,
        hypothesis: &mut Hypothesis,
    ) -> CoreResult<()> {
        // For each piece of supporting evidence, validate it exists
        hypothesis
            .supporting_evidence
            .retain(|ref_| self.events.contains_key(&ref_.event_id));
        hypothesis
            .contradicting_evidence
            .retain(|ref_| self.events.contains_key(&ref_.event_id));

        // Recalculate confidence based on evidence
        hypothesis.confidence = self.calculate_confidence(hypothesis);

        Ok(())
    }

    /// Calculate confidence based on evidence.
    fn calculate_confidence(
        &self,
        hypothesis: &Hypothesis,
    ) -> Confidence {
        let support_weight: f32 = hypothesis
            .supporting_evidence
            .iter()
            .map(|e| e.weight)
            .sum();
        let contradict_weight: f32 = hypothesis
            .contradicting_evidence
            .iter()
            .map(|e| e.weight)
            .sum();

        let net_support = support_weight - contradict_weight;

        if net_support <= 0.0 {
            Confidence::Insufficient
        } else if net_support < 0.5 {
            Confidence::Weak
        } else if net_support < 1.5 {
            Confidence::Moderate
        } else if net_support < 3.0 {
            Confidence::Strong
        } else {
            Confidence::Established
        }
    }

    /// Find contradicting evidence for a hypothesis.
    pub fn find_contradictions(
        &self,
        _hypothesis: &Hypothesis,
    ) -> Vec<EvidenceRef> {
        let contradictions = Vec::new();

        // Look for events that contradict the hypothesis
        // This is a simplified implementation
        for _event in self.events.values() {
            // Check if event contradicts based on hypothesis type
            // For now, return empty
        }

        contradictions
    }

    /// Get all evidence for a hypothesis.
    pub fn get_all_evidence(
        &self,
        hypothesis: &Hypothesis,
    ) -> Vec<&Event> {
        hypothesis
            .supporting_evidence
            .iter()
            .filter_map(|ref_| self.events.get(&ref_.event_id))
            .collect()
    }
}

/// Evidence chain for tracing causality.
#[derive(Debug, Clone)]
pub struct EvidenceChain {
    pub hypothesis_id: ubundent_core::HypothesisId,
    pub links: Vec<EvidenceLink>,
}

#[derive(Debug, Clone)]
pub struct EvidenceLink {
    pub event_id: EventId,
    pub role: EvidenceRole,
    pub weight: f32,
    pub reasoning: String,
}

impl EvidenceChain {
    /// Create a new evidence chain.
    pub fn new(hypothesis_id: ubundent_core::HypothesisId) -> Self {
        Self { hypothesis_id, links: Vec::new() }
    }

    /// Add a link to the chain.
    pub fn add_link(
        &mut self,
        event_id: EventId,
        role: EvidenceRole,
        weight: f32,
        reasoning: String,
    ) {
        self.links
            .push(EvidenceLink { event_id, role, weight, reasoning });
    }

    /// Calculate total support weight.
    pub fn total_support(&self) -> f32 {
        self.links
            .iter()
            .filter(|l| l.role == EvidenceRole::Supports)
            .map(|l| l.weight)
            .sum()
    }

    /// Calculate total contradiction weight.
    pub fn total_contradiction(&self) -> f32 {
        self.links
            .iter()
            .filter(|l| l.role == EvidenceRole::Contradicts)
            .map(|l| l.weight)
            .sum()
    }
}
