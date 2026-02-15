use clap::Parser;
use ratatui::style::Color;

#[derive(Parser, Debug, Clone)]
#[command(name = "swarm-dash", about = "TUI dashboard for Claude Code Agent Teams")]
pub struct CliArgs {
    /// Number of agents to spawn in demo mode
    #[arg(long, default_value_t = 0)]
    pub agents: usize,

    /// Run in demo mode with simulated agents
    #[arg(long)]
    pub demo: bool,

    /// Attach to an existing swarm team by name
    #[arg(long)]
    pub attach: Option<String>,

    /// Team name for a new swarm session
    #[arg(long, default_value = "default")]
    pub team: String,

    /// Custom command to run for each agent (defaults to "claude")
    #[arg(long)]
    pub command: Option<String>,
}

/// Input mode determines how keystrokes are routed
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    /// Meta-keys active: Tab, j/k, numbers, etc. for dashboard navigation
    Dashboard,
    /// All keystrokes pass through to the focused agent's PTY
    Terminal,
}

/// Which panel currently has focus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusPanel {
    AgentList,
    TerminalView,
    LogViewer,
    TaskBoard,
    MessageFeed,
}

impl FocusPanel {
    pub fn next(self) -> Self {
        match self {
            FocusPanel::AgentList => FocusPanel::TerminalView,
            FocusPanel::TerminalView => FocusPanel::LogViewer,
            FocusPanel::LogViewer => FocusPanel::AgentList,
            FocusPanel::TaskBoard => FocusPanel::AgentList,
            FocusPanel::MessageFeed => FocusPanel::AgentList,
        }
    }
}

/// Theme colors for the dashboard
pub struct Theme;

impl Theme {
    pub const BORDER_FOCUSED: Color = Color::Cyan;
    pub const BORDER_UNFOCUSED: Color = Color::DarkGray;
    pub const AGENT_ACTIVE: Color = Color::Green;
    pub const AGENT_INACTIVE: Color = Color::DarkGray;
    pub const AGENT_SELECTED: Color = Color::Yellow;
    pub const TITLE_FG: Color = Color::White;
    pub const STATUS_BAR_BG: Color = Color::DarkGray;
    pub const STATUS_BAR_FG: Color = Color::White;
    pub const TASK_DONE: Color = Color::Green;
    pub const TASK_IN_PROGRESS: Color = Color::Yellow;
    pub const TASK_PENDING: Color = Color::DarkGray;
    pub const LOG_TIMESTAMP: Color = Color::DarkGray;
    pub const LOG_AGENT_NAME: Color = Color::Cyan;
    pub const MODE_DASHBOARD: Color = Color::Blue;
    pub const MODE_TERMINAL: Color = Color::Green;
}
