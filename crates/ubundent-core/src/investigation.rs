//! Investigation types and configuration.

use crate::error::{CoreError, CoreResult};
use crate::identity::InvestigationId;
use crate::provenance::ObservationQuality;
use crate::time::WallTime;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

/// Target application specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetApplication {
    /// Command to execute.
    pub command: String,
    /// Command arguments.
    pub args: Vec<String>,
    /// Working directory.
    pub cwd: Option<String>,
    /// Environment variables (redacted).
    pub env: HashMap<String, String>,
    /// User-provided name.
    pub name: Option<String>,
}

impl TargetApplication {
    /// Create new target application.
    pub fn new(
        command: impl Into<String>,
        args: Vec<String>,
    ) -> Self {
        Self { command: command.into(), args, cwd: None, env: HashMap::new(), name: None }
    }

    /// Get full command line for display.
    pub fn command_line(&self) -> String {
        let mut parts = vec![self.command.clone()];
        parts.extend(self.args.iter().cloned());
        parts.join(" ")
    }

    /// Get short name for display.
    pub fn short_name(&self) -> String {
        self.name.clone().unwrap_or_else(|| {
            self.command
                .split('/')
                .next_back()
                .unwrap_or(&self.command)
                .to_string()
        })
    }
}

impl fmt::Display for TargetApplication {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.command_line())
    }
}

/// Collection configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollectionConfig {
    /// Polling interval in milliseconds.
    pub interval_ms: u32,
    /// Maximum events to collect per investigation.
    pub max_events: u64,
    /// Maximum memory usage in MB.
    pub max_memory_mb: u32,
    /// Argument redaction patterns (regex).
    pub redaction_patterns: Vec<String>,
    /// Whether to capture stdout/stderr.
    pub capture_stdio: bool,
    /// Whether to track child processes.
    pub track_children: bool,
    /// Process include filters (command name patterns).
    pub include_patterns: Vec<String>,
    /// Process exclude filters (command name patterns).
    pub exclude_patterns: Vec<String>,
}

impl Default for CollectionConfig {
    fn default() -> Self {
        Self {
            interval_ms: 100,
            max_events: 100_000,
            max_memory_mb: 512,
            redaction_patterns: vec![
                "(?i)password".to_string(),
                "(?i)secret".to_string(),
                "(?i)token".to_string(),
                "(?i)api[_-]?key".to_string(),
                "(?i)private[_-]?key".to_string(),
            ],
            capture_stdio: true,
            track_children: true,
            include_patterns: Vec::new(),
            exclude_patterns: Vec::new(),
        }
    }
}

impl CollectionConfig {
    /// Validate configuration.
    pub fn validate(&self) -> CoreResult<()> {
        if self.interval_ms == 0 {
            return Err(CoreError::configuration("interval_ms must be > 0"));
        }
        if self.interval_ms < 10 {
            return Err(CoreError::configuration("interval_ms must be >= 10 (minimum 10ms)"));
        }
        if self.max_events == 0 {
            return Err(CoreError::configuration("max_events must be > 0"));
        }
        if self.max_memory_mb == 0 {
            return Err(CoreError::configuration("max_memory_mb must be > 0"));
        }
        // Validate regex patterns
        for pattern in &self.redaction_patterns {
            regex::Regex::new(pattern).map_err(|e| {
                CoreError::configuration(format!("invalid redaction pattern '{}': {}", pattern, e))
            })?;
        }
        for pattern in &self.include_patterns {
            regex::Regex::new(pattern).map_err(|e| {
                CoreError::configuration(format!("invalid include pattern '{}': {}", pattern, e))
            })?;
        }
        for pattern in &self.exclude_patterns {
            regex::Regex::new(pattern).map_err(|e| {
                CoreError::configuration(format!("invalid exclude pattern '{}': {}", pattern, e))
            })?;
        }
        Ok(())
    }
}

/// Investigation analysis status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisStatus {
    /// Not yet analyzed.
    Pending,
    /// Analysis in progress.
    Running,
    /// Analysis completed successfully.
    Completed,
    /// Analysis failed.
    Failed,
    /// Analysis needs re-run (engine updated).
    Stale,
}

impl AnalysisStatus {
    /// Get display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            AnalysisStatus::Pending => "Pending",
            AnalysisStatus::Running => "Running",
            AnalysisStatus::Completed => "Completed",
            AnalysisStatus::Failed => "Failed",
            AnalysisStatus::Stale => "Stale",
        }
    }
}

impl fmt::Display for AnalysisStatus {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

impl Default for AnalysisStatus {
    fn default() -> Self {
        AnalysisStatus::Pending
    }
}

/// Complete investigation record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Investigation {
    /// Unique investigation ID.
    pub id: InvestigationId,
    /// User-provided name.
    pub name: Option<String>,
    /// Target application.
    pub target: TargetApplication,
    /// Start time (wall-clock).
    pub started_at: WallTime,
    /// Start time (monotonic).
    pub started_mono: crate::time::MonoTime,
    /// End time (wall-clock).
    pub ended_at: Option<WallTime>,
    /// End time (monotonic).
    pub ended_mono: Option<crate::time::MonoTime>,
    /// Process exit status.
    pub exit_status: Option<crate::event::ExitStatus>,
    /// Collection configuration.
    pub config: CollectionConfig,
    /// Total event count.
    pub event_count: u64,
    /// Unique process count.
    pub process_count: u64,
    /// Collection quality assessment.
    pub quality: ObservationQuality,
    /// Analysis status.
    pub analysis_status: AnalysisStatus,
    /// Analysis algorithm version.
    pub analysis_version: Option<String>,
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
    /// Last update timestamp.
    pub updated_at: DateTime<Utc>,
}

impl Investigation {
    /// Create a new investigation.
    pub fn new(
        target: TargetApplication,
        config: CollectionConfig,
        started_at: WallTime,
        started_mono: crate::time::MonoTime,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: InvestigationId::new(),
            name: None,
            target,
            started_at,
            started_mono,
            ended_at: None,
            ended_mono: None,
            exit_status: None,
            config,
            event_count: 0,
            process_count: 0,
            quality: ObservationQuality::Unknown,
            analysis_status: AnalysisStatus::Pending,
            analysis_version: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Mark investigation as ended.
    pub fn mark_ended(
        &mut self,
        ended_at: WallTime,
        ended_mono: crate::time::MonoTime,
        exit_status: crate::event::ExitStatus,
    ) {
        self.ended_at = Some(ended_at);
        self.ended_mono = Some(ended_mono);
        self.exit_status = Some(exit_status);
        self.updated_at = Utc::now();
    }

    /// Update event count.
    pub fn increment_event_count(&mut self) {
        self.event_count += 1;
        self.updated_at = Utc::now();
    }

    /// Update process count.
    pub fn set_process_count(
        &mut self,
        count: u64,
    ) {
        self.process_count = count;
        self.updated_at = Utc::now();
    }

    /// Update quality assessment.
    pub fn set_quality(
        &mut self,
        quality: ObservationQuality,
    ) {
        self.quality = quality;
        self.updated_at = Utc::now();
    }

    /// Update analysis status.
    pub fn set_analysis_status(
        &mut self,
        status: AnalysisStatus,
        version: Option<String>,
    ) {
        self.analysis_status = status;
        self.analysis_version = version;
        self.updated_at = Utc::now();
    }

    /// Get investigation duration (wall-clock).
    pub fn duration_wall(&self) -> Option<chrono::Duration> {
        self.ended_at
            .map(|end| end.inner() - self.started_at.inner())
    }

    /// Get investigation duration (monotonic).
    pub fn duration_mono(&self) -> Option<std::time::Duration> {
        self.ended_mono.map(|end| end - self.started_mono)
    }

    /// Check if investigation is complete.
    pub fn is_complete(&self) -> bool {
        self.ended_at.is_some()
    }

    /// Get display name.
    pub fn display_name(&self) -> String {
        self.name
            .clone()
            .unwrap_or_else(|| self.target.short_name())
    }

    /// Get short ID for display.
    pub fn short_id(&self) -> String {
        self.id.short()
    }
}

impl fmt::Display for Investigation {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(
            f,
            "Investigation {} ({}) - {} events, {} processes",
            self.short_id(),
            self.display_name(),
            self.event_count,
            self.process_count
        )
    }
}

/// Investigation filter for listing/querying.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvestigationFilter {
    /// Filter by date range (start).
    pub from: Option<DateTime<Utc>>,
    /// Filter by date range (end).
    pub to: Option<DateTime<Utc>>,
    /// Filter by target application name.
    pub application: Option<String>,
    /// Filter by exit status.
    pub exit_status: Option<crate::event::ExitStatus>,
    /// Filter by analysis status.
    pub analysis_status: Option<AnalysisStatus>,
    /// Filter by investigation ID prefix.
    pub id_prefix: Option<String>,
    /// Maximum results.
    pub limit: Option<usize>,
    /// Offset for pagination.
    pub offset: Option<usize>,
}

/// Causal hypothesis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hypothesis {
    /// Unique hypothesis ID.
    pub id: crate::identity::HypothesisId,
    /// Investigation this hypothesis belongs to.
    pub investigation_id: crate::identity::InvestigationId,
    /// Human-readable description.
    pub description: String,
    /// Supporting evidence references.
    pub supporting_evidence: Vec<crate::provenance::EvidenceRef>,
    /// Contradicting evidence references.
    pub contradicting_evidence: Vec<crate::provenance::EvidenceRef>,
    /// Confidence classification.
    pub confidence: crate::provenance::Confidence,
    /// Known limitations.
    pub limitations: Option<String>,
    /// Algorithm version that generated this.
    pub algorithm_version: String,
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
}

impl Hypothesis {
    /// Create a new hypothesis.
    pub fn new(
        investigation_id: crate::identity::InvestigationId,
        description: String,
        supporting_evidence: Vec<crate::provenance::EvidenceRef>,
        contradicting_evidence: Vec<crate::provenance::EvidenceRef>,
        confidence: crate::provenance::Confidence,
        limitations: Option<String>,
        algorithm_version: String,
    ) -> Self {
        Self {
            id: crate::identity::HypothesisId::new(),
            investigation_id,
            description,
            supporting_evidence,
            contradicting_evidence,
            confidence,
            limitations,
            algorithm_version,
            created_at: Utc::now(),
        }
    }
}

impl InvestigationFilter {
    /// Create a new filter.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set date range.
    pub fn with_date_range(
        mut self,
        from: Option<DateTime<Utc>>,
        to: Option<DateTime<Utc>>,
    ) -> Self {
        self.from = from;
        self.to = to;
        self
    }

    /// Set application filter.
    pub fn with_application(
        mut self,
        app: impl Into<String>,
    ) -> Self {
        self.application = Some(app.into());
        self
    }

    /// Set exit status filter.
    pub fn with_exit_status(
        mut self,
        status: crate::event::ExitStatus,
    ) -> Self {
        self.exit_status = Some(status);
        self
    }

    /// Set limit.
    pub fn with_limit(
        mut self,
        limit: usize,
    ) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set offset.
    pub fn with_offset(
        mut self,
        offset: usize,
    ) -> Self {
        self.offset = Some(offset);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{MonoTime, WallTime};

    #[test]
    fn test_target_application() {
        let target = TargetApplication::new("myapp", vec!["--flag".to_string(), "arg".to_string()]);
        assert_eq!(target.command, "myapp");
        assert_eq!(target.args.len(), 2);
        assert_eq!(target.command_line(), "myapp --flag arg");
    }

    #[test]
    fn test_collection_config_default() {
        let config = CollectionConfig::default();
        assert_eq!(config.interval_ms, 100);
        assert_eq!(config.max_events, 100_000);
        assert!(!config.redaction_patterns.is_empty());
    }

    #[test]
    fn test_collection_config_validation() {
        let mut config = CollectionConfig::default();
        assert!(config.validate().is_ok());

        config.interval_ms = 0;
        assert!(config.validate().is_err());

        config.interval_ms = 5;
        assert!(config.validate().is_err());

        config.interval_ms = 100;
        config.max_events = 0;
        assert!(config.validate().is_err());

        config.max_events = 1000;
        config.redaction_patterns = vec!["[invalid".to_string()];
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_investigation_creation() {
        let target = TargetApplication::new("test", vec![]);
        let config = CollectionConfig::default();
        let started_at = WallTime::now();
        let started_mono = MonoTime::now();

        let inv = Investigation::new(target, config, started_at, started_mono);

        assert!(!inv.id.as_uuid().is_nil());
        assert_eq!(inv.event_count, 0);
        assert_eq!(inv.process_count, 0);
        assert_eq!(inv.analysis_status, AnalysisStatus::Pending);
        assert!(!inv.is_complete());
    }

    #[test]
    fn test_investigation_mark_ended() {
        let target = TargetApplication::new("test", vec![]);
        let config = CollectionConfig::default();
        let started_at = WallTime::now();
        let started_mono = MonoTime::from_millis(1000);

        let mut inv = Investigation::new(target, config, started_at, started_mono);

        let ended_at = WallTime::now();
        let ended_mono = MonoTime::from_millis(5000);
        let exit_status = crate::event::ExitStatus::Exited(0);

        inv.mark_ended(ended_at, ended_mono, exit_status);

        assert!(inv.is_complete());
        assert_eq!(inv.exit_status, Some(exit_status));
        assert_eq!(inv.duration_mono().unwrap().as_millis(), 4000);
    }

    #[test]
    fn test_investigation_filter() {
        let filter = InvestigationFilter::new()
            .with_application("myapp")
            .with_limit(10)
            .with_offset(20);

        assert_eq!(filter.application, Some("myapp".to_string()));
        assert_eq!(filter.limit, Some(10));
        assert_eq!(filter.offset, Some(20));
    }
}
