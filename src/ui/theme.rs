use ratatui::style::{Color, Modifier, Style};

use crate::config::Theme;

/// Get the style for a focused panel border
pub fn focused_border_style() -> Style {
    Style::default().fg(Theme::BORDER_FOCUSED)
}

/// Get the style for an unfocused panel border
pub fn unfocused_border_style() -> Style {
    Style::default().fg(Theme::BORDER_UNFOCUSED)
}

/// Get the style for the title of a panel
pub fn title_style() -> Style {
    Style::default()
        .fg(Theme::TITLE_FG)
        .add_modifier(Modifier::BOLD)
}

/// Get the style for the status bar
pub fn status_bar_style() -> Style {
    Style::default()
        .fg(Theme::STATUS_BAR_FG)
        .bg(Theme::STATUS_BAR_BG)
}

/// Style for active agent indicator
pub fn agent_active_style() -> Style {
    Style::default().fg(Theme::AGENT_ACTIVE)
}

/// Style for inactive agent indicator
pub fn agent_inactive_style() -> Style {
    Style::default().fg(Theme::AGENT_INACTIVE)
}

/// Style for selected agent
pub fn agent_selected_style() -> Style {
    Style::default()
        .fg(Theme::AGENT_SELECTED)
        .add_modifier(Modifier::BOLD)
}

/// Style for dashboard mode indicator
pub fn mode_dashboard_style() -> Style {
    Style::default()
        .fg(Color::White)
        .bg(Theme::MODE_DASHBOARD)
        .add_modifier(Modifier::BOLD)
}

/// Style for terminal mode indicator
pub fn mode_terminal_style() -> Style {
    Style::default()
        .fg(Color::White)
        .bg(Theme::MODE_TERMINAL)
        .add_modifier(Modifier::BOLD)
}
