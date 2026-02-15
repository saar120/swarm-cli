use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem};
use ratatui::Frame;

use crate::app::App;
use crate::config::Theme;
use crate::swarm::types::TaskStatus;
use crate::ui::theme;

/// Render the task board sidebar panel
pub fn render_task_board(frame: &mut Frame, app: &App, area: Rect, focused: bool) {
    let border_style = if focused {
        theme::focused_border_style()
    } else {
        theme::unfocused_border_style()
    };

    let tasks = app.task_store.all();
    let title = format!(
        " Tasks {}/{} ",
        app.task_store.completed_count(),
        app.task_store.total_count()
    );

    let block = Block::default()
        .title(title)
        .title_style(theme::title_style())
        .borders(Borders::ALL)
        .border_style(border_style);

    if tasks.is_empty() {
        let empty = List::new(vec![ListItem::new("  No tasks")])
            .block(block)
            .style(Style::default().fg(ratatui::style::Color::DarkGray));
        frame.render_widget(empty, area);
        return;
    }

    let items: Vec<ListItem> = tasks
        .iter()
        .map(|task| {
            let (icon, status_style) = match task.status {
                TaskStatus::Completed => (
                    "\u{2713}",
                    Style::default().fg(Theme::TASK_DONE),
                ),
                TaskStatus::InProgress => (
                    "\u{27F3}",
                    Style::default()
                        .fg(Theme::TASK_IN_PROGRESS)
                        .add_modifier(Modifier::BOLD),
                ),
                TaskStatus::Pending => (
                    "\u{2026}",
                    Style::default().fg(Theme::TASK_PENDING),
                ),
                TaskStatus::Failed => (
                    "\u{2717}",
                    Style::default().fg(ratatui::style::Color::Red),
                ),
                TaskStatus::Blocked => (
                    "\u{25CB}",
                    Style::default().fg(ratatui::style::Color::DarkGray),
                ),
            };

            // Truncate title to fit sidebar
            let max_len = area.width.saturating_sub(6) as usize;
            let title: String = task.title.chars().take(max_len).collect();

            let line = Line::from(vec![
                Span::raw(" "),
                Span::styled(icon, status_style),
                Span::raw(" "),
                Span::styled(&task.id, Style::default().add_modifier(Modifier::DIM)),
                Span::raw(" "),
                Span::raw(title),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}
