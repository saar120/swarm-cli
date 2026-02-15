use chrono::{DateTime, Local, Utc};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem};
use ratatui::Frame;

use crate::app::App;
use crate::config::Theme;
use crate::ui::theme;

/// A single log entry
#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub agent_name: String,
    pub content: String,
    pub is_system: bool,
}

/// Stores log entries from all agents
pub struct LogStore {
    entries: Vec<LogEntry>,
    max_entries: usize,
}

impl LogStore {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            max_entries: 5000,
        }
    }

    /// Add raw PTY output as log entry (strips ANSI codes for readability)
    pub fn add_raw(&mut self, agent_name: &str, data: &[u8]) {
        if data.is_empty() {
            return;
        }

        // Strip ANSI escape codes for the log
        let clean = strip_ansi_escapes::strip(data);
        let text = String::from_utf8_lossy(&clean);

        // Split into lines
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            self.entries.push(LogEntry {
                timestamp: Utc::now(),
                agent_name: agent_name.to_string(),
                content: trimmed.to_string(),
                is_system: false,
            });
        }

        self.trim();
    }

    /// Add a system-generated log message
    pub fn add_system(&mut self, content: &str) {
        self.entries.push(LogEntry {
            timestamp: Utc::now(),
            agent_name: "System".to_string(),
            content: content.to_string(),
            is_system: true,
        });
        self.trim();
    }

    /// Get recent entries (last N)
    pub fn recent(&self, count: usize) -> &[LogEntry] {
        let start = self.entries.len().saturating_sub(count);
        &self.entries[start..]
    }

    fn trim(&mut self) {
        if self.entries.len() > self.max_entries {
            self.entries
                .drain(0..self.entries.len() - self.max_entries);
        }
    }
}

/// Render the log viewer panel
pub fn render_log_viewer(frame: &mut Frame, app: &App, area: Rect, focused: bool) {
    let border_style = if focused {
        theme::focused_border_style()
    } else {
        theme::unfocused_border_style()
    };

    let block = Block::default()
        .title(" Logs ")
        .title_style(theme::title_style())
        .borders(Borders::ALL)
        .border_style(border_style);

    // Calculate how many log lines fit in the area
    let inner_height = area.height.saturating_sub(2) as usize;
    let entries = app.log_store.recent(inner_height);

    if entries.is_empty() {
        let empty = List::new(vec![ListItem::new("  Waiting for agent output...")])
            .block(block)
            .style(Style::default().fg(ratatui::style::Color::DarkGray));
        frame.render_widget(empty, area);
        return;
    }

    let items: Vec<ListItem> = entries
        .iter()
        .map(|entry| {
            let local_time: DateTime<Local> = entry.timestamp.into();
            let time_str = local_time.format("%H:%M:%S").to_string();

            let agent_style = if entry.is_system {
                Style::default()
                    .fg(ratatui::style::Color::Magenta)
                    .add_modifier(Modifier::ITALIC)
            } else {
                Style::default().fg(Theme::LOG_AGENT_NAME)
            };

            // Truncate content to fit in available width
            let max_content_len = area.width.saturating_sub(22) as usize;
            let content: String = entry.content.chars().take(max_content_len).collect();

            let line = Line::from(vec![
                Span::styled(time_str, Style::default().fg(Theme::LOG_TIMESTAMP)),
                Span::raw(" "),
                Span::styled(
                    format!("[{:>8}]", entry.agent_name),
                    agent_style,
                ),
                Span::raw(" "),
                Span::raw(content),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}
