use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::app::App;
use crate::config::{FocusPanel, InputMode};
use crate::ui::agent_list::render_agent_list;
use crate::ui::help_overlay::render_help_overlay;
use crate::ui::log_viewer::render_log_viewer;
use crate::ui::message_feed::render_message_feed;
use crate::ui::task_board::render_task_board;
use crate::ui::terminal_view::render_terminal_view;
use crate::ui::theme;

/// Main layout renderer
pub fn render_layout(frame: &mut Frame, app: &App) {
    let size = frame.area();

    // Main vertical split: content area + status bar
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(size);

    let content_area = main_chunks[0];
    let status_area = main_chunks[1];

    // Content: sidebar (left) + main area (right)
    let horizontal_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(22), Constraint::Min(40)])
        .split(content_area);

    let sidebar_area = horizontal_chunks[0];
    let main_area = horizontal_chunks[1];

    // Sidebar: agent list + task board + message feed
    let sidebar_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(35),
            Constraint::Percentage(35),
            Constraint::Percentage(30),
        ])
        .split(sidebar_area);

    let agent_list_area = sidebar_chunks[0];
    let task_board_area = sidebar_chunks[1];
    let message_feed_area = sidebar_chunks[2];

    // Main area: terminal (top) + log viewer (bottom)
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(main_area);

    let terminal_area = main_chunks[0];
    let log_area = main_chunks[1];

    // Render all panels
    render_agent_list(
        frame,
        app,
        agent_list_area,
        app.focus == FocusPanel::AgentList,
    );
    render_task_board(
        frame,
        app,
        task_board_area,
        app.focus == FocusPanel::TaskBoard,
    );
    render_message_feed(
        frame,
        app,
        message_feed_area,
        app.focus == FocusPanel::MessageFeed,
    );
    render_terminal_view(
        frame,
        app,
        terminal_area,
        app.focus == FocusPanel::TerminalView,
    );
    render_log_viewer(
        frame,
        app,
        log_area,
        app.focus == FocusPanel::LogViewer,
    );

    // Render status bar
    render_status_bar(frame, app, status_area);

    // Render help overlay if active
    if app.show_help {
        render_help_overlay(frame, size);
    }
}

/// Render the bottom status bar
fn render_status_bar(frame: &mut Frame, app: &App, area: Rect) {
    let mode_span = match app.input_mode {
        InputMode::Dashboard => Span::styled(" DASHBOARD ", theme::mode_dashboard_style()),
        InputMode::Terminal => Span::styled(" TERMINAL ", theme::mode_terminal_style()),
    };

    let agent_count = app.agent_manager.count();
    let task_progress = format!(
        " Tasks: {}/{} ",
        app.task_store.completed_count(),
        app.task_store.total_count()
    );

    let help_hint = match app.input_mode {
        InputMode::Dashboard => {
            " [Tab] switch  [j/k] navigate  [1-9] agent  [i] terminal  [?] help  [q] quit "
        }
        InputMode::Terminal => " [Esc] dashboard mode  |  typing goes to agent PTY ",
    };

    let line = Line::from(vec![
        mode_span,
        Span::styled(
            format!(" Agents: {} ", agent_count),
            theme::status_bar_style(),
        ),
        Span::styled(task_progress, theme::status_bar_style()),
        Span::styled(help_hint, theme::status_bar_style()),
    ]);

    let status = Paragraph::new(line).style(theme::status_bar_style());
    frame.render_widget(status, area);
}
