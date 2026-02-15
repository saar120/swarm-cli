use chrono::{DateTime, Local};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem};
use ratatui::Frame;

use crate::app::App;
use crate::config::Theme;
use crate::ui::theme;

/// Render the message feed sidebar panel
pub fn render_message_feed(frame: &mut Frame, app: &App, area: Rect, focused: bool) {
    let border_style = if focused {
        theme::focused_border_style()
    } else {
        theme::unfocused_border_style()
    };

    let block = Block::default()
        .title(" Messages ")
        .title_style(theme::title_style())
        .borders(Borders::ALL)
        .border_style(border_style);

    let inner_height = area.height.saturating_sub(2) as usize;
    let messages = app.message_store.recent(inner_height);

    if messages.is_empty() {
        let empty = List::new(vec![ListItem::new("  No messages")])
            .block(block)
            .style(Style::default().fg(ratatui::style::Color::DarkGray));
        frame.render_widget(empty, area);
        return;
    }

    let items: Vec<ListItem> = messages
        .iter()
        .map(|msg| {
            let local_time: DateTime<Local> = msg.timestamp.into();
            let time_str = local_time.format("%H:%M").to_string();

            let header = Line::from(vec![
                Span::styled(
                    time_str,
                    Style::default().fg(Theme::LOG_TIMESTAMP),
                ),
                Span::raw(" "),
                Span::styled(
                    &msg.from,
                    Style::default()
                        .fg(Theme::LOG_AGENT_NAME)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    " \u{2192} ",
                    Style::default().fg(ratatui::style::Color::DarkGray),
                ), // →
                Span::styled(
                    &msg.to,
                    Style::default().fg(Theme::LOG_AGENT_NAME),
                ),
            ]);

            ListItem::new(vec![header])
        })
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}
