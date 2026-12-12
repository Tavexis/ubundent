//! Custom TUI widgets.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, StatefulWidget, Widget},
};

/// Investigation list widget.
pub struct InvestigationList {
    pub items: Vec<InvestigationItem>,
    pub state: ListState,
}

#[derive(Debug, Clone)]
pub struct InvestigationItem {
    pub id: String,
    pub name: String,
    pub target: String,
    pub started: String,
    pub events: u64,
    pub processes: u64,
    pub status: String,
}

impl InvestigationList {
    pub fn new(items: Vec<InvestigationItem>) -> Self {
        let mut state = ListState::default();
        if !items.is_empty() {
            state.select(Some(0));
        }
        Self { items, state }
    }

    pub fn next(&mut self) {
        let i = match self.state.selected() {
            Some(i) => (i + 1).min(self.items.len() - 1),
            None => 0,
        };
        self.state.select(Some(i));
    }

    pub fn previous(&mut self) {
        let i = match self.state.selected() {
            Some(i) => i.saturating_sub(1),
            None => 0,
        };
        self.state.select(Some(i));
    }

    pub fn selected(&self) -> Option<&InvestigationItem> {
        self.state.selected().and_then(|i| self.items.get(i))
    }
}

impl StatefulWidget for &InvestigationList {
    type State = ListState;

    fn render(
        self,
        area: Rect,
        buf: &mut Buffer,
        state: &mut Self::State,
    ) {
        let items: Vec<ListItem> = self
            .items
            .iter()
            .map(|item| {
                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(&item.id, Style::default().fg(Color::Cyan)),
                        Span::raw("  "),
                        Span::styled(
                            &item.name,
                            Style::default()
                                .fg(Color::White)
                                .add_modifier(ratatui::style::Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::raw("  "),
                        Span::styled(&item.target, Style::default().fg(Color::Gray)),
                    ]),
                    Line::from(vec![
                        Span::raw("  "),
                        Span::styled(&item.started, Style::default().fg(Color::Gray)),
                        Span::raw(" | "),
                        Span::styled(
                            format!("{} events", item.events),
                            Style::default().fg(Color::Blue),
                        ),
                        Span::raw(" | "),
                        Span::styled(
                            format!("{} procs", item.processes),
                            Style::default().fg(Color::Green),
                        ),
                        Span::raw(" | "),
                        Span::styled(&item.status, Style::default().fg(Color::Yellow)),
                    ]),
                ])
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Investigations"),
            )
            .highlight_style(Style::default().bg(Color::DarkGray).fg(Color::White));
        StatefulWidget::render(list, area, buf, state);
    }
}

/// Event timeline widget.
pub struct TimelineWidget {
    pub events: Vec<TimelineEvent>,
    pub selected: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct TimelineEvent {
    pub timestamp: String,
    pub event_type: String,
    pub process: String,
    pub description: String,
}

impl TimelineWidget {
    pub fn new(events: Vec<TimelineEvent>) -> Self {
        Self { events, selected: None }
    }
}

impl Widget for &TimelineWidget {
    fn render(
        self,
        area: Rect,
        buf: &mut Buffer,
    ) {
        let items: Vec<ListItem> = self
            .events
            .iter()
            .enumerate()
            .map(|(i, event)| {
                let style = if self.selected == Some(i) {
                    Style::default().bg(Color::DarkGray).fg(Color::White)
                } else {
                    Style::default()
                };

                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(&event.timestamp, Style::default().fg(Color::Cyan)),
                        Span::raw(" "),
                        Span::styled(
                            &event.event_type,
                            Style::default()
                                .fg(Color::Yellow)
                                .add_modifier(ratatui::style::Modifier::BOLD),
                        ),
                        Span::raw(" "),
                        Span::styled(&event.process, Style::default().fg(Color::Blue)),
                    ]),
                    Line::from(vec![
                        Span::raw("  "),
                        Span::styled(&event.description, Style::default().fg(Color::White)),
                    ]),
                ])
                .style(style)
            })
            .collect();

        let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Timeline"));
        Widget::render(list, area, buf);
    }
}

/// Process tree widget.
pub struct ProcessTreeWidget {
    pub nodes: Vec<ProcessTreeNode>,
    pub selected: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct ProcessTreeNode {
    pub pid: i32,
    pub name: String,
    pub ppid: Option<i32>,
    pub children: Vec<usize>, // Indices into the nodes vector
    pub depth: usize,
    pub state: String,
}

impl ProcessTreeWidget {
    pub fn new(nodes: Vec<ProcessTreeNode>) -> Self {
        Self { nodes, selected: None }
    }
}

impl Widget for &ProcessTreeWidget {
    fn render(
        self,
        area: Rect,
        buf: &mut Buffer,
    ) {
        let items: Vec<ListItem> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(i, node)| {
                let indent = "  ".repeat(node.depth);
                let style = if self.selected == Some(i) {
                    Style::default().bg(Color::DarkGray).fg(Color::White)
                } else {
                    Style::default()
                };

                ListItem::new(vec![Line::from(vec![
                    Span::styled(
                        format!("{}PID {}", indent, node.pid),
                        Style::default().fg(Color::Cyan),
                    ),
                    Span::raw(" "),
                    Span::styled(
                        &node.name,
                        Style::default()
                            .fg(Color::White)
                            .add_modifier(ratatui::style::Modifier::BOLD),
                    ),
                    Span::raw(" "),
                    Span::styled(&node.state, Style::default().fg(Color::Yellow)),
                ])])
                .style(style)
            })
            .collect();

        let list =
            List::new(items).block(Block::default().borders(Borders::ALL).title("Process Tree"));
        Widget::render(list, area, buf);
    }
}

/// Hypothesis list widget.
pub struct HypothesisWidget {
    pub hypotheses: Vec<HypothesisItem>,
    pub selected: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct HypothesisItem {
    pub id: String,
    pub confidence: String,
    pub description: String,
    pub supporting: usize,
    pub contradicting: usize,
}

impl HypothesisWidget {
    pub fn new(hypotheses: Vec<HypothesisItem>) -> Self {
        Self { hypotheses, selected: None }
    }
}

impl Widget for &HypothesisWidget {
    fn render(
        self,
        area: Rect,
        buf: &mut Buffer,
    ) {
        let items: Vec<ListItem> = self
            .hypotheses
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let conf_color = match h.confidence.as_str() {
                    "Strong" | "Established" => Color::Green,
                    "Moderate" => Color::Yellow,
                    "Weak" => Color::Blue,
                    _ => Color::Red,
                };

                let style = if self.selected == Some(i) {
                    Style::default().bg(Color::DarkGray).fg(Color::White)
                } else {
                    Style::default()
                };

                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(&h.id, Style::default().fg(Color::Cyan)),
                        Span::raw(" "),
                        Span::styled(
                            &h.confidence,
                            Style::default()
                                .fg(conf_color)
                                .add_modifier(ratatui::style::Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::raw("  "),
                        Span::styled(&h.description, Style::default().fg(Color::White)),
                    ]),
                    Line::from(vec![
                        Span::raw("  "),
                        Span::styled(
                            format!("↑{} ↓{}", h.supporting, h.contradicting),
                            Style::default().fg(Color::Gray),
                        ),
                    ]),
                ])
                .style(style)
            })
            .collect();

        let list =
            List::new(items).block(Block::default().borders(Borders::ALL).title("Hypotheses"));
        Widget::render(list, area, buf);
    }
}
