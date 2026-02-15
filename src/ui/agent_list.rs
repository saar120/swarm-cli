use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem};
use ratatui::Frame;

use crate::app::App;
use crate::ui::theme;

/// Render the agent list sidebar panel
pub fn render_agent_list(frame: &mut Frame, app: &App, area: Rect, focused: bool) {
    let border_style = if focused {
        theme::focused_border_style()
    } else {
        theme::unfocused_border_style()
    };

    let block = Block::default()
        .title(" Agents ")
        .title_style(theme::title_style())
        .borders(Borders::ALL)
        .border_style(border_style);

    let agents = app.agent_manager.agents_ordered();

    if agents.is_empty() {
        let empty_msg = List::new(vec![ListItem::new("  No agents")])
            .block(block)
            .style(Style::default().fg(ratatui::style::Color::DarkGray));
        frame.render_widget(empty_msg, area);
        return;
    }

    let items: Vec<ListItem> = agents
        .iter()
        .enumerate()
        .map(|(i, agent)| {
            let is_selected = i == app.agent_manager.selected_index;
            let status_icon = if agent.is_alive { "\u{25CF}" } else { "\u{25CB}" }; // ● or ○

            let icon_style = if agent.is_alive {
                theme::agent_active_style()
            } else {
                theme::agent_inactive_style()
            };

            let name_style = if is_selected {
                theme::agent_selected_style()
            } else {
                Style::default()
            };

            let selector = if is_selected { " \u{2190}" } else { "" }; // ←

            let line = Line::from(vec![
                Span::raw(" "),
                Span::styled(status_icon, icon_style),
                Span::raw(" "),
                Span::styled(
                    format!("{} ({})", agent.name, agent.role),
                    name_style,
                ),
                Span::styled(selector, Style::default().fg(ratatui::style::Color::Yellow)),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}
