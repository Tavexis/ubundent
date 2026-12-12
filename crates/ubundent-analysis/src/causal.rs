//! Causal hypothesis generation.

use crate::temporal::TemporalAnalyzer;
use ubundent_core::{Confidence, Event, EvidenceRef, Hypothesis, HypothesisId, InvestigationId};

/// Causal analysis engine.
pub struct CausalAnalyzer {
    events: Vec<Event>,
    temporal: TemporalAnalyzer,
}

impl CausalAnalyzer {
    /// Create a new causal analyzer.
    pub fn new(events: Vec<Event>) -> Self {
        let temporal = TemporalAnalyzer::new(events.clone());
        Self { events, temporal }
    }

    /// Generate hypotheses for an investigation.
    pub fn generate_hypotheses(
        &self,
        investigation_id: InvestigationId,
    ) -> Vec<Hypothesis> {
        let mut hypotheses = Vec::new();

        // Find failure events
        let failure_events = self.find_failure_events();

        for failure in failure_events {
            // Generate hypotheses for each failure
            let failure_hypotheses = self.analyze_failure(investigation_id, failure);
            hypotheses.extend(failure_hypotheses);
        }

        // Sort by confidence (highest first)
        hypotheses.sort_by(|a, b| b.confidence.cmp(&a.confidence));

        hypotheses
    }

    /// Find failure events in the investigation.
    fn find_failure_events(&self) -> Vec<&Event> {
        self.events
            .iter()
            .filter(|e| {
                matches!(
                    e.event_type,
                    ubundent_core::EventType::ProcessExited
                        | ubundent_core::EventType::ProcessDisappeared
                )
            })
            .collect()
    }

    /// Analyze a single failure event.
    fn analyze_failure(
        &self,
        investigation_id: InvestigationId,
        failure: &Event,
    ) -> Vec<Hypothesis> {
        let mut hypotheses = Vec::new();

        // Get preceding events within a window
        let window = ubundent_core::time::MonoTime::from_secs(60); // 1 minute window
        let preceding = self.temporal.preceding_events(failure.id, window);

        // Hypothesis 1: Resource exhaustion
        if let Some(resource_hypothesis) =
            self.check_resource_exhaustion(investigation_id, failure, &preceding)
        {
            hypotheses.push(resource_hypothesis);
        }

        // Hypothesis 2: Process dependency failure
        if let Some(dep_hypothesis) =
            self.check_dependency_failure(investigation_id, failure, &preceding)
        {
            hypotheses.push(dep_hypothesis);
        }

        // Hypothesis 3: Signal/interrupt
        if let Some(signal_hypothesis) = self.check_signal_failure(investigation_id, failure) {
            hypotheses.push(signal_hypothesis);
        }

        // Hypothesis 4: Generic "preceding events may be related"
        if !preceding.is_empty() {
            hypotheses.push(self.create_generic_hypothesis(investigation_id, failure, &preceding));
        }

        hypotheses
    }

    /// Check for resource exhaustion (OOM, CPU starvation, etc.).
    fn check_resource_exhaustion(
        &self,
        investigation_id: InvestigationId,
        failure: &Event,
        preceding: &[&Event],
    ) -> Option<Hypothesis> {
        let mut supporting = Vec::new();
        let contradicting = Vec::new();

        for event in preceding {
            if let ubundent_core::EventPayload::ResourceSnapshot { resources, .. } = &event.payload
            {
                // Check for high memory usage
                if resources.rss_bytes > 1_000_000_000 {
                    // > 1GB
                    supporting.push(EvidenceRef::supports(event.id, 0.7));
                }
                // Check for high CPU
                if resources.cpu_percent > 90.0 {
                    supporting.push(EvidenceRef::supports(event.id, 0.6));
                }
                // Check for FD exhaustion
                if resources.fd_count > 10000 {
                    supporting.push(EvidenceRef::supports(event.id, 0.8));
                }
            }
        }

        if supporting.is_empty() {
            None
        } else {
            let confidence = if supporting.iter().any(|e| e.weight > 0.7) {
                Confidence::Moderate
            } else {
                Confidence::Weak
            };

            Some(Hypothesis {
                id: HypothesisId::new(),
                investigation_id,
                description: format!("Resource exhaustion may have caused failure of PID {}", 
                    failure.process.as_ref().map(|p| p.pid).unwrap_or(ubundent_core::identity::Pid::new(0))),
                supporting_evidence: supporting,
                contradicting_evidence: contradicting,
                confidence,
                limitations: Some("Based on resource snapshots preceding failure; correlation does not imply causation".to_string()),
                algorithm_version: "0.1.0".to_string(),
                created_at: chrono::Utc::now(),
            })
        }
    }

    /// Check for dependency failure (parent/child process).
    fn check_dependency_failure(
        &self,
        investigation_id: InvestigationId,
        failure: &Event,
        preceding: &[&Event],
    ) -> Option<Hypothesis> {
        let failure_pid = failure.process.as_ref()?.pid;
        let mut supporting = Vec::new();

        for event in preceding {
            if let Some(process) = &event.process {
                if process.pid != failure_pid {
                    // Different process - could be parent or sibling
                    supporting.push(EvidenceRef::context(event.id, 0.3));
                }
            }
        }

        if supporting.is_empty() {
            None
        } else {
            Some(Hypothesis {
                id: HypothesisId::new(),
                investigation_id,
                description: format!(
                    "Failure of PID {} may be related to other process activity",
                    failure_pid
                ),
                supporting_evidence: supporting,
                contradicting_evidence: Vec::new(),
                confidence: Confidence::Weak,
                limitations: Some(
                    "Temporal proximity only; no causal mechanism established".to_string(),
                ),
                algorithm_version: "0.1.0".to_string(),
                created_at: chrono::Utc::now(),
            })
        }
    }

    /// Check for signal/interrupt failure.
    fn check_signal_failure(
        &self,
        investigation_id: InvestigationId,
        failure: &Event,
    ) -> Option<Hypothesis> {
        if let ubundent_core::EventPayload::ProcessExited { status, .. } = &failure.payload {
            if let ubundent_core::event::ExitStatus::Signaled(sig) = status {
                return Some(Hypothesis {
                    id: HypothesisId::new(),
                    investigation_id,
                    description: format!(
                        "Process terminated by signal {} ({})",
                        sig,
                        signal_name(*sig)
                    ),
                    supporting_evidence: vec![EvidenceRef::supports(failure.id, 1.0)],
                    contradicting_evidence: Vec::new(),
                    confidence: Confidence::Strong,
                    limitations: Some(
                        "Signal termination is direct evidence; source of signal may be external"
                            .to_string(),
                    ),
                    algorithm_version: "0.1.0".to_string(),
                    created_at: chrono::Utc::now(),
                });
            }
        }
        None
    }

    /// Create a generic hypothesis based on temporal proximity.
    fn create_generic_hypothesis(
        &self,
        investigation_id: InvestigationId,
        failure: &Event,
        preceding: &[&Event],
    ) -> Hypothesis {
        let supporting: Vec<EvidenceRef> = preceding
            .iter()
            .map(|e| EvidenceRef::context(e.id, 0.2))
            .collect();

        Hypothesis {
            id: HypothesisId::new(),
            investigation_id,
            description: format!("Failure of PID {} preceded by {} events; relationship unclear", 
                failure.process.as_ref().map(|p| p.pid).unwrap_or(ubundent_core::identity::Pid::new(0)),
                preceding.len()),
            supporting_evidence: supporting,
            contradicting_evidence: Vec::new(),
            confidence: Confidence::Insufficient,
            limitations: Some("Hypothesis based solely on temporal proximity; no causal mechanism identified. Temporal precedence does not imply causation.".to_string()),
            algorithm_version: "0.1.0".to_string(),
            created_at: chrono::Utc::now(),
        }
    }
}

/// Get signal name from number.
fn signal_name(sig: i32) -> &'static str {
    match sig {
        1 => "SIGHUP",
        2 => "SIGINT",
        3 => "SIGQUIT",
        4 => "SIGILL",
        5 => "SIGTRAP",
        6 => "SIGABRT",
        7 => "SIGBUS",
        8 => "SIGFPE",
        9 => "SIGKILL",
        11 => "SIGSEGV",
        13 => "SIGPIPE",
        14 => "SIGALRM",
        15 => "SIGTERM",
        _ => "UNKNOWN",
    }
}
