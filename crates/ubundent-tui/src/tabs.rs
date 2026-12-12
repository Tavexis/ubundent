//! Tab implementations for TUI.

use crate::widgets::{
    HypothesisItem, HypothesisWidget, ProcessTreeNode, ProcessTreeWidget, TimelineEvent,
    TimelineWidget,
};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;
use ubundent_core::InvestigationId;

/// Tab trait for common behavior.
pub trait TabView {
    fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
    );
    fn handle_key(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> bool;
}

/// Overview tab.
pub struct OverviewTab {
    pub investigation_id: Option<InvestigationId>,
}

impl OverviewTab {
    pub fn new(investigation_id: Option<InvestigationId>) -> Self {
        Self { investigation_id }
    }
}

impl TabView for OverviewTab {
    fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
    ) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(10), Constraint::Min(10)])
            .split(area);

        // Summary panel
        let summary = Paragraph::new(vec![
            Line::from(vec![Span::styled(
                "Investigation Summary",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from(vec![
                Span::styled("ID: ", Style::default().fg(Color::Gray)),
                Span::styled(
                    self.investigation_id
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| "None".to_string()),
                    Style::default().fg(Color::White),
                ),
            ]),
            Line::from(vec![
                Span::styled("Status: ", Style::default().fg(Color::Gray)),
                Span::styled("Ready", Style::default().fg(Color::Green)),
            ]),
            Line::from(""),
            Line::from("Press [Tab] to navigate, [q] to quit."),
        ])
        .block(Block::default().borders(Borders::ALL).title("Overview"));

        frame.render_widget(summary, chunks[0]);

        // Quick stats
        let stats = Paragraph::new(vec![
            Line::from(vec![Span::styled(
                "Quick Stats",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from("Events: 0"),
            Line::from("Processes: 0"),
            Line::from("Duration: N/A"),
        ])
        .block(Block::default().borders(Borders::ALL).title("Statistics"));

        frame.render_widget(stats, chunks[1]);
    }

    fn handle_key(
        &mut self,
        _key: crossterm::event::KeyEvent,
    ) -> bool {
        false
    }
}

/// Timeline tab.
pub struct TimelineTab {
    pub widget: TimelineWidget,
}

impl TimelineTab {
    pub fn new(events: Vec<TimelineEvent>) -> Self {
        Self { widget: TimelineWidget::new(events) }
    }
}

impl TabView for TimelineTab {
    fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
    ) {
        frame.render_widget(&self.widget, area);
    }

    fn handle_key(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> bool {
        use crossterm::event::KeyCode;
        match key.code {
            KeyCode::Up => {
                if let Some(sel) = self.widget.selected {
                    if sel > 0 {
                        self.widget.selected = Some(sel - 1);
                        return true;
                    }
                } else if !self.widget.events.is_empty() {
                    self.widget.selected = Some(self.widget.events.len() - 1);
                    return true;
                }
            }
            KeyCode::Down => {
                if let Some(sel) = self.widget.selected {
                    if sel < self.widget.events.len() - 1 {
                        self.widget.selected = Some(sel + 1);
                        return true;
                    }
                } else if !self.widget.events.is_empty() {
                    self.widget.selected = Some(0);
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

/// Process tree tab.
pub struct ProcessTreeTab {
    pub widget: ProcessTreeWidget,
}

impl ProcessTreeTab {
    pub fn new(nodes: Vec<ProcessTreeNode>) -> Self {
        Self { widget: ProcessTreeWidget::new(nodes) }
    }
}

impl TabView for ProcessTreeTab {
    fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
    ) {
        frame.render_widget(&self.widget, area);
    }

    fn handle_key(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> bool {
        use crossterm::event::KeyCode;
        match key.code {
            KeyCode::Up => {
                if let Some(sel) = self.widget.selected {
                    if sel > 0 {
                        self.widget.selected = Some(sel - 1);
                        return true;
                    }
                }
            }
            KeyCode::Down => {
                if let Some(sel) = self.widget.selected {
                    if sel < self.widget.nodes.len() - 1 {
                        self.widget.selected = Some(sel + 1);
                        return true;
                    }
                }
            }
            _ => {}
        }
        false
    }
}

/// Graph tab.
pub struct GraphTab {
    pub investigation_id: Option<InvestigationId>,
}

impl GraphTab {
    pub fn new(investigation_id: Option<InvestigationId>) -> Self {
        Self { investigation_id }
    }
}

impl TabView for GraphTab {
    fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
    ) {
        let msg = Paragraph::new(vec![
            Line::from(vec![Span::styled(
                "Relationship Graph",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from("Graph visualization - TODO"),
            Line::from(""),
            Line::from("Features planned:"),
            Line::from("  - Interactive node/edge exploration"),
            Line::from("  - Filtering by relationship type"),
            Line::from("  - Subgraph extraction"),
            Line::from("  - Path finding"),
        ])
        .block(Block::default().borders(Borders::ALL).title("Graph"));

        frame.render_widget(msg, area);
    }

    fn handle_key(
        &mut self,
        _key: crossterm::event::KeyEvent,
    ) -> bool {
        false
    }
}

/// Evidence tab.
pub struct EvidenceTab {
    pub investigation_id: Option<InvestigationId>,
}

impl EvidenceTab {
    pub fn new(investigation_id: Option<InvestigationId>) -> Self {
        Self { investigation_id }
    }
}

impl TabView for EvidenceTab {
    fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
    ) {
        let msg = Paragraph::new(vec![
            Line::from(vec![Span::styled(
                "Evidence Viewer",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from("Evidence inspection - TODO"),
            Line::from(""),
            Line::from("Features planned:"),
            Line::from("  - Evidence chain visualization"),
            Line::from("  - Support/contradiction weighting"),
            Line::from("  - Source provenance"),
        ])
        .block(Block::default().borders(Borders::ALL).title("Evidence"));

        frame.render_widget(msg, area);
    }

    fn handle_key(
        &mut self,
        _key: crossterm::event::KeyEvent,
    ) -> bool {
        false
    }
}

/// Hypotheses tab.
pub struct HypothesesTab {
    pub widget: HypothesisWidget,
}

impl HypothesesTab {
    pub fn new(hypotheses: Vec<HypothesisItem>) -> Self {
        Self { widget: HypothesisWidget::new(hypotheses) }
    }
}

impl TabView for HypothesesTab {
    fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
    ) {
        frame.render_widget(&self.widget, area);
    }

    fn handle_key(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> bool {
        use crossterm::event::KeyCode;
        match key.code {
            KeyCode::Up => {
                if let Some(sel) = self.widget.selected {
                    if sel > 0 {
                        self.widget.selected = Some(sel - 1);
                        return true;
                    }
                }
            }
            KeyCode::Down => {
                if let Some(sel) = self.widget.selected {
                    if sel < self.widget.hypotheses.len() - 1 {
                        self.widget.selected = Some(sel + 1);
                        return true;
                    }
                }
            }
            _ => {}
        }
        false
    }
}

/// Comparison tab.
pub struct ComparisonTab {
    pub investigation_id: Option<InvestigationId>,
}

impl ComparisonTab {
    pub fn new(investigation_id: Option<InvestigationId>) -> Self {
        Self { investigation_id }
    }
}

impl TabView for ComparisonTab {
    fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
    ) {
        let msg = Paragraph::new(vec![
            Line::from(vec![Span::styled(
                "Investigation Comparison",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from("Comparison view - TODO"),
            Line::from(""),
            Line::from("Features planned:"),
            Line::from("  - Side-by-side timeline comparison"),
            Line::from("  - Diff view for events/processes"),
            Line::from("  - Hypothesis comparison"),
        ])
        .block(Block::default().borders(Borders::ALL).title("Compare"));

        frame.render_widget(msg, area);
    }

    fn handle_key(
        &mut self,
        _key: crossterm::event::KeyEvent,
    ) -> bool {
        false
    }
}

/// Settings tab.
pub struct SettingsTab {
    pub investigation_id: Option<InvestigationId>,
}

impl SettingsTab {
    pub fn new(investigation_id: Option<InvestigationId>) -> Self {
        Self { investigation_id }
    }
}

impl TabView for SettingsTab {
    fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
    ) {
        let msg = Paragraph::new(vec![
            Line::from(vec![Span::styled(
                "Settings",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from("Settings - TODO"),
            Line::from(""),
            Line::from("Planned settings:"),
            Line::from("  - Theme selection"),
            Line::from("  - Refresh rate"),
            Line::from("  - Key bindings"),
            Line::from("  - Display options"),
        ])
        .block(Block::default().borders(Borders::ALL).title("Settings"));

        frame.render_widget(msg, area);
    }

    fn handle_key(
        &mut self,
        _key: crossterm::event::KeyEvent,
    ) -> bool {
        false
    }
}
