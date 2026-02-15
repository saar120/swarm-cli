use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;
use tui_term::widget::PseudoTerminal;

use crate::app::App;
use crate::config::InputMode;
use crate::ui::theme;

/// Render the main terminal view showing the focused agent's PTY output
pub fn render_terminal_view(frame: &mut Frame, app: &App, area: Rect, focused: bool) {
    let border_style = if focused {
        if app.input_mode == InputMode::Terminal {
            // Green border when in terminal input mode
            Style::default().fg(ratatui::style::Color::Green)
        } else {
            theme::focused_border_style()
        }
    } else {
        theme::unfocused_border_style()
    };

    let agent = app.agent_manager.focused_agent();

    let title = match agent {
        Some(a) => {
            let mode_indicator = if app.input_mode == InputMode::Terminal {
                " [INPUT] "
            } else {
                ""
            };
            format!(" Active: {} ({}) {}", a.name, a.role, mode_indicator)
        }
        None => " No Agent Selected ".to_string(),
    };

    let block = Block::default()
        .title(title)
        .title_style(theme::title_style())
        .borders(Borders::ALL)
        .border_style(border_style);

    if let Some(agent) = agent {
        if let Ok(parser) = agent.parser.lock() {
            let pseudo_term = PseudoTerminal::new(parser.screen()).block(block);
            frame.render_widget(pseudo_term, area);
            return;
        }
    }

    // Fallback: empty panel with instructions
    let instructions = if app.agent_manager.count() == 0 {
        "No agents running.\n\nStart with: swarm-dash --agents 1\nOr:         swarm-dash --demo"
    } else {
        "Select an agent from the sidebar to view its terminal."
    };

    let placeholder = Paragraph::new(instructions)
        .block(block)
        .style(Style::default().fg(ratatui::style::Color::DarkGray));
    frame.render_widget(placeholder, area);
}
