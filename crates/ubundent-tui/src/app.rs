//! TUI application main loop.

use crossterm::{
    event::{self, Event, KeyCode, KeyEvent},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, widgets::Paragraph, Terminal};
use std::io::{self, Stdout};
use ubundent_core::InvestigationId;

/// TUI application state.
pub struct App {
    pub should_quit: bool,
    pub current_tab: Tab,
    pub investigation_id: Option<InvestigationId>,
    pub tabs: Vec<Tab>,
}

/// Available tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Timeline,
    ProcessTree,
    Graph,
    Evidence,
    Hypotheses,
    Comparison,
    Settings,
}

impl Tab {
    /// Get tab title.
    pub fn title(&self) -> &'static str {
        match self {
            Tab::Overview => "Overview",
            Tab::Timeline => "Timeline",
            Tab::ProcessTree => "Process Tree",
            Tab::Graph => "Graph",
            Tab::Evidence => "Evidence",
            Tab::Hypotheses => "Hypotheses",
            Tab::Comparison => "Compare",
            Tab::Settings => "Settings",
        }
    }

    /// Get all tabs in order.
    pub fn all() -> &'static [Tab] {
        &[
            Tab::Overview,
            Tab::Timeline,
            Tab::ProcessTree,
            Tab::Graph,
            Tab::Evidence,
            Tab::Hypotheses,
            Tab::Comparison,
            Tab::Settings,
        ]
    }
}

impl Default for App {
    fn default() -> Self {
        Self {
            should_quit: false,
            current_tab: Tab::Overview,
            investigation_id: None,
            tabs: Tab::all().to_vec(),
        }
    }
}

impl App {
    /// Create a new app.
    pub fn new(investigation_id: Option<InvestigationId>) -> Self {
        Self { investigation_id, ..Default::default() }
    }

    /// Run the application.
    pub fn run(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    ) -> io::Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| self.draw(frame))?;

            if let Event::Key(key) = event::read()? {
                self.handle_key(key);
            }
        }
        Ok(())
    }

    /// Handle key events.
    fn handle_key(
        &mut self,
        key: KeyEvent,
    ) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Tab => self.next_tab(),
            KeyCode::BackTab => self.prev_tab(),
            KeyCode::Right => self.next_tab(),
            KeyCode::Left => self.prev_tab(),
            _ => {}
        }
    }

    /// Switch to next tab.
    fn next_tab(&mut self) {
        let current_idx = self
            .tabs
            .iter()
            .position(|&t| t == self.current_tab)
            .unwrap_or(0);
        self.current_tab = self.tabs[(current_idx + 1) % self.tabs.len()];
    }

    /// Switch to previous tab.
    fn prev_tab(&mut self) {
        let current_idx = self
            .tabs
            .iter()
            .position(|&t| t == self.current_tab)
            .unwrap_or(0);
        let len = self.tabs.len();
        self.current_tab = self.tabs[(current_idx + len - 1) % len];
    }

    /// Draw the UI.
    fn draw(
        &self,
        frame: &mut ratatui::Frame,
    ) {
        use ratatui::layout::{Constraint, Direction, Layout};
        use ratatui::style::{Color, Style};
        use ratatui::text::{Line, Span};
        use ratatui::widgets::{Block, Borders, Tabs};

        let size = frame.area();

        // Create layout
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header with tabs
                Constraint::Min(10),   // Content
                Constraint::Length(1), // Status bar
            ])
            .split(size);

        // Draw tabs
        let tab_titles: Vec<Line> = self
            .tabs
            .iter()
            .map(|tab| {
                let style = if *tab == self.current_tab {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(ratatui::style::Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };
                Line::from(Span::styled(tab.title(), style))
            })
            .collect();

        let tabs_widget = Tabs::new(tab_titles)
            .block(Block::default().borders(Borders::ALL).title("UBUNDENT"))
            .select(
                self.tabs
                    .iter()
                    .position(|&t| t == self.current_tab)
                    .unwrap_or(0),
            )
            .style(Style::default().fg(Color::White))
            .highlight_style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            );

        frame.render_widget(tabs_widget, chunks[0]);

        // Draw content based on current tab
        let content = match self.current_tab {
            Tab::Overview => self.draw_overview(),
            Tab::Timeline => Paragraph::new("Timeline view - TODO"),
            Tab::ProcessTree => Paragraph::new("Process Tree view - TODO"),
            Tab::Graph => Paragraph::new("Graph view - TODO"),
            Tab::Evidence => Paragraph::new("Evidence view - TODO"),
            Tab::Hypotheses => Paragraph::new("Hypotheses view - TODO"),
            Tab::Comparison => Paragraph::new("Comparison view - TODO"),
            Tab::Settings => Paragraph::new("Settings view - TODO"),
        };
        frame.render_widget(content, chunks[1]);

        // Draw status bar
        let status = Paragraph::new(format!(
            "Investigation: {} | Events: 0 | Processes: 0 | Tab: {} | [q] Quit [Tab] Switch",
            self.investigation_id
                .map(|id| id.short())
                .unwrap_or_else(|| "none".to_string()),
            self.current_tab.title()
        ))
        .block(Block::default().borders(Borders::ALL))
        .style(Style::default().fg(Color::Gray));

        frame.render_widget(status, chunks[2]);
    }

    /// Draw overview tab.
    fn draw_overview(&self) -> Paragraph<'_> {
        use ratatui::style::{Color, Style};
        use ratatui::text::{Line, Span};

        let lines = vec![
            Line::from(vec![Span::styled(
                "UBUNDENT Investigation Overview",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Investigation: ", Style::default().fg(Color::Gray)),
                Span::styled(
                    self.investigation_id
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| "None selected".to_string()),
                    Style::default().fg(Color::White),
                ),
            ]),
            Line::from(""),
            Line::from("Press [Tab] to switch views, [q] to quit."),
        ];

        Paragraph::new(lines)
            .block(
                ratatui::widgets::Block::default()
                    .borders(ratatui::widgets::Borders::ALL)
                    .title("Overview"),
            )
            .style(Style::default().fg(Color::White))
    }
}

/// Initialize terminal for TUI.
pub fn init_terminal() -> io::Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(io::stdout());
    Terminal::new(backend)
}

/// Restore terminal after TUI.
pub fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()
}
