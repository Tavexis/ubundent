//! Output formatting for CLI.

use comfy_table::{Attribute, Cell, Color, Table};
use serde_json;
use ubundent_core::{ColorMode, Event, Hypothesis, Investigation, OutputFormat};

/// Format investigations as a table.
pub fn format_investigations(
    investigations: &[Investigation],
    format: OutputFormat,
    color_mode: ColorMode,
) -> String {
    match format {
        OutputFormat::Json => serde_json::to_string_pretty(investigations).unwrap_or_default(),
        OutputFormat::JsonLines => investigations
            .iter()
            .map(|inv| serde_json::to_string(inv).unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n"),
        OutputFormat::Csv => {
            let mut wtr = csv::Writer::from_writer(Vec::new());
            for inv in investigations {
                wtr.serialize(InvestigationCsv::from(inv)).ok();
            }
            String::from_utf8(wtr.into_inner().unwrap_or_default()).unwrap_or_default()
        }
        OutputFormat::Table => {
            let mut table = Table::new();
            table.set_header(vec![
                "ID",
                "Name",
                "Target",
                "Started",
                "Events",
                "Processes",
                "Status",
                "Quality",
            ]);

            for inv in investigations {
                let color = if color_mode.should_colorize() {
                    Color::Cyan
                } else {
                    Color::Reset
                };

                table.add_row(vec![
                    Cell::new(&inv.short_id()).fg(color),
                    Cell::new(&inv.display_name()),
                    Cell::new(&inv.target.short_name()),
                    Cell::new(&inv.started_at.to_display()),
                    Cell::new(inv.event_count.to_string()),
                    Cell::new(inv.process_count.to_string()),
                    Cell::new(format!("{}", inv.analysis_status)),
                    Cell::new(format!("{}", inv.quality)),
                ]);
            }

            table.to_string()
        }
    }
}

/// Format a single investigation.
pub fn format_investigation(
    investigation: &Investigation,
    format: OutputFormat,
    _color_mode: ColorMode,
) -> String {
    match format {
        OutputFormat::Json => serde_json::to_string_pretty(investigation).unwrap_or_default(),
        OutputFormat::JsonLines => serde_json::to_string(investigation).unwrap_or_default(),
        OutputFormat::Csv => {
            let mut wtr = csv::Writer::from_writer(Vec::new());
            wtr.serialize(InvestigationCsv::from(investigation)).ok();
            String::from_utf8(wtr.into_inner().unwrap_or_default()).unwrap_or_default()
        }
        OutputFormat::Table => {
            let mut table = Table::new();
            table.set_header(vec!["Property", "Value"]);

            let rows = vec![
                ("ID", investigation.id.to_string()),
                ("Name", investigation.name.clone().unwrap_or_default()),
                ("Target", investigation.target.command_line()),
                ("Started (wall)", investigation.started_at.to_display()),
                ("Started (mono)", investigation.started_mono.to_string()),
                (
                    "Ended (wall)",
                    investigation
                        .ended_at
                        .map(|t| t.to_display())
                        .unwrap_or_else(|| "running".to_string()),
                ),
                (
                    "Ended (mono)",
                    investigation
                        .ended_mono
                        .map(|t| t.to_string())
                        .unwrap_or_else(|| "running".to_string()),
                ),
                (
                    "Exit Status",
                    investigation
                        .exit_status
                        .map(|s| format!("{}", s))
                        .unwrap_or_else(|| "N/A".to_string()),
                ),
                ("Events", investigation.event_count.to_string()),
                ("Processes", investigation.process_count.to_string()),
                ("Quality", format!("{}", investigation.quality)),
                ("Analysis Status", format!("{}", investigation.analysis_status)),
                ("Analysis Version", investigation.analysis_version.clone().unwrap_or_default()),
                ("Created", investigation.created_at.to_rfc3339()),
                ("Updated", investigation.updated_at.to_rfc3339()),
            ];

            for (key, value) in rows {
                table.add_row(vec![Cell::new(key), Cell::new(value)]);
            }

            table.to_string()
        }
    }
}

/// Format events as a table.
pub fn format_events(
    events: &[Event],
    format: OutputFormat,
    color_mode: ColorMode,
) -> String {
    match format {
        OutputFormat::Json => serde_json::to_string_pretty(events).unwrap_or_default(),
        OutputFormat::JsonLines => events
            .iter()
            .map(|e| serde_json::to_string(e).unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n"),
        OutputFormat::Csv => {
            let mut wtr = csv::Writer::from_writer(Vec::new());
            for event in events {
                wtr.serialize(EventCsv::from(event)).ok();
            }
            String::from_utf8(wtr.into_inner().unwrap_or_default()).unwrap_or_default()
        }
        OutputFormat::Table => {
            let mut table = Table::new();
            table.set_header(vec!["Time", "Type", "ID", "Process", "Description"]);

            for event in events {
                let time_str = event.timestamp_wall.to_display();
                let type_str = event.event_type.short_name().to_string();
                let id_str = event.id.short();
                let process_str = event
                    .process
                    .as_ref()
                    .map(|p| p.to_string())
                    .unwrap_or_default();
                let desc = event.short_description();

                table.add_row(vec![
                    Cell::new(time_str),
                    Cell::new(type_str),
                    Cell::new(id_str),
                    Cell::new(process_str),
                    Cell::new(desc),
                ]);
            }

            table.to_string()
        }
    }
}

/// Format hypotheses as a table.
pub fn format_hypotheses(
    hypotheses: &[Hypothesis],
    format: OutputFormat,
    color_mode: ColorMode,
) -> String {
    match format {
        OutputFormat::Json => serde_json::to_string_pretty(hypotheses).unwrap_or_default(),
        OutputFormat::JsonLines => hypotheses
            .iter()
            .map(|h| serde_json::to_string(h).unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n"),
        OutputFormat::Csv => {
            let mut wtr = csv::Writer::from_writer(Vec::new());
            for h in hypotheses {
                wtr.serialize(HypothesisCsv::from(h)).ok();
            }
            String::from_utf8(wtr.into_inner().unwrap_or_default()).unwrap_or_default()
        }
        OutputFormat::Table => {
            let mut table = Table::new();
            table.set_header(vec![
                "ID",
                "Confidence",
                "Description",
                "Supporting",
                "Contradicting",
            ]);

            for h in hypotheses {
                let conf_color = if color_mode.should_colorize() {
                    match h.confidence {
                        ubundent_core::Confidence::Strong
                        | ubundent_core::Confidence::Established => Color::Green,
                        ubundent_core::Confidence::Moderate => Color::Yellow,
                        ubundent_core::Confidence::Weak => Color::Blue,
                        _ => Color::Red,
                    }
                } else {
                    Color::Reset
                };

                table.add_row(vec![
                    Cell::new(h.id.short()),
                    Cell::new(h.confidence.short_name())
                        .fg(conf_color)
                        .add_attribute(Attribute::Bold),
                    Cell::new(&h.description),
                    Cell::new(h.supporting_evidence.len().to_string()),
                    Cell::new(h.contradicting_evidence.len().to_string()),
                ]);
            }

            table.to_string()
        }
    }
}

/// CSV serialization helpers.
#[derive(serde::Serialize)]
struct InvestigationCsv {
    id: String,
    name: String,
    target: String,
    started_at: String,
    event_count: u64,
    process_count: u64,
    quality: String,
    analysis_status: String,
}

impl From<&Investigation> for InvestigationCsv {
    fn from(inv: &Investigation) -> Self {
        Self {
            id: inv.id.to_string(),
            name: inv.name.clone().unwrap_or_default(),
            target: inv.target.command_line(),
            started_at: inv.started_at.to_rfc3339(),
            event_count: inv.event_count,
            process_count: inv.process_count,
            quality: format!("{}", inv.quality),
            analysis_status: format!("{}", inv.analysis_status),
        }
    }
}

#[derive(serde::Serialize)]
struct EventCsv {
    id: String,
    investigation_id: String,
    timestamp: String,
    event_type: String,
    process: String,
    description: String,
}

impl From<&Event> for EventCsv {
    fn from(event: &Event) -> Self {
        Self {
            id: event.id.to_string(),
            investigation_id: event.investigation_id.to_string(),
            timestamp: event.timestamp_wall.to_rfc3339(),
            event_type: format!("{}", event.event_type),
            process: event
                .process
                .as_ref()
                .map(|p| p.to_string())
                .unwrap_or_default(),
            description: event.short_description(),
        }
    }
}

#[derive(serde::Serialize)]
struct HypothesisCsv {
    id: String,
    investigation_id: String,
    confidence: String,
    description: String,
    supporting_count: usize,
    contradicting_count: usize,
}

impl From<&Hypothesis> for HypothesisCsv {
    fn from(h: &Hypothesis) -> Self {
        Self {
            id: h.id.to_string(),
            investigation_id: h.investigation_id.to_string(),
            confidence: h.confidence.short_name().to_string(),
            description: h.description.clone(),
            supporting_count: h.supporting_evidence.len(),
            contradicting_count: h.contradicting_evidence.len(),
        }
    }
}
