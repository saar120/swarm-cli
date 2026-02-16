# swarm-dashboard

A rich TUI (Terminal User Interface) dashboard for managing and monitoring Claude Code Agent Teams. Spawn multiple AI agent processes, monitor their output in real time, and coordinate tasks and messages between agents -- all from a single terminal.

```
┌──────────────────────┬──────────────────────────────────────┐
│ Agents               │  Terminal View                       │
│  ● agent-1 (active)  │  $ claude ...                        │
│  ● agent-2 (active)  │                                      │
│  ○ agent-3           │                                      │
├──────────────────────┤                                      │
│ Tasks                │                                      │
│  ✓ Setup project     ├──────────────────────────────────────┤
│  ⟳ Implement auth    │  Log Viewer                          │
│  … Write tests       │  [12:01:05] agent-1: spawned         │
├──────────────────────┤  [12:01:06] agent-2: spawned         │
│ Messages             │                                      │
│  agent-1 → agent-2   │                                      │
└──────────────────────┴──────────────────────────────────────┘
│ DASHBOARD │ Team: default │ Agents: 3 │ Focus: Terminal     │
└─────────────────────────────────────────────────────────────┘
```

## Prerequisites

- **Rust 1.70+** (install via [rustup](https://rustup.rs/))
- A terminal emulator with 256-color support
- Linux or macOS (PTY support required)
- [Claude Code](https://docs.anthropic.com/en/docs/claude-code) installed (for running real agents)

## Installation

Clone the repository and build:

```bash
git clone <repo-url> swarm-cli
cd swarm-cli
cargo build --release
```

The compiled binary will be at `./target/release/swarm-dash`.

Optionally, install it to your Cargo bin directory:

```bash
cargo install --path .
```

## Quick Start

### Demo mode

Run with simulated agents to try out the dashboard without needing Claude Code installed:

```bash
swarm-dash --demo
```

This starts 3 demo agents with simulated terminal output.

### Spawn agents

Start a session with a specific number of Claude Code agents:

```bash
swarm-dash --agents 3
```

### Named teams

Organize agents into named teams:

```bash
swarm-dash --agents 4 --team my-project
```

### Attach to an existing team

If a team is already running, attach to it:

```bash
swarm-dash --attach my-project
```

### Custom command

Use a command other than `claude` for each agent:

```bash
swarm-dash --agents 2 --command /path/to/my-agent
```

## CLI Reference

```
swarm-dash [OPTIONS]

Options:
  --demo               Run in demo mode with simulated agents
  --agents <N>         Number of agents to spawn (default: 0)
  --team <NAME>        Team name for the session (default: "default")
  --attach <NAME>      Attach to an existing swarm team by name
  --command <CMD>      Custom command to run for each agent (default: "claude")
  -h, --help           Print help
```

## Keybindings

### Dashboard Mode

| Key                  | Action                          |
|----------------------|---------------------------------|
| `Tab` / `Shift+Tab`  | Cycle focus between panels     |
| `j` / `k` / Arrows  | Navigate agent list             |
| `1`-`9`             | Jump to agent by number         |
| `i` / `Enter`       | Enter terminal mode             |
| `l`                  | Focus log viewer               |
| `t`                  | Focus agent list               |
| `f`                  | Toggle full-screen terminal    |
| `?`                  | Toggle help overlay            |
| `q`                  | Quit                           |
| `Ctrl+C`            | Force quit                      |

### Terminal Mode

| Key         | Action                              |
|-------------|-------------------------------------|
| `Esc`       | Return to dashboard mode            |
| Any key     | Passed directly to the agent's PTY  |

## Dashboard Panels

- **Agents List** -- Shows all agents with live status indicators (`●` alive, `○` dead). Select an agent to view its terminal output.
- **Task Board** -- Tracks task status across the team (`✓` done, `⟳` in-progress, `…` pending, `✗` failed, `○` blocked).
- **Message Feed** -- Displays inter-agent messages with timestamps.
- **Terminal View** -- Live PTY output of the currently focused agent. Enter terminal mode to type directly into the agent.
- **Log Viewer** -- System-level logs and agent lifecycle events.

## Configuration

### Filesystem Paths

The dashboard reads and watches the following directories:

| Path | Purpose |
|------|---------|
| `~/.claude/teams/<team>/` | Team configuration directory |
| `~/.claude/teams/<team>/config.json` | Team member definitions |
| `~/.claude/tasks/<team>/` | Task files for the team |

### Environment Variables

The dashboard sets these environment variables for each spawned agent:

| Variable | Description |
|----------|-------------|
| `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS` | Set to `1` to enable the teams feature |
| `CLAUDE_CODE_TEAM_NAME` | The team name |
| `CLAUDE_CODE_AGENT_NAME` | The individual agent name |
| `TERM` | Set to `xterm-256color` |

### Logging

Application logs are written to a file (not stdout, to avoid interfering with the TUI):

- **Linux:** `~/.local/share/swarm-dashboard.log`
- **Fallback:** `/tmp/swarm-dashboard.log`

## Project Structure

```
src/
├── main.rs              # Entry point, async runtime setup
├── app.rs               # Main App struct, event loop, state management
├── config.rs            # CLI arguments, input modes, theme constants
├── agent/
│   ├── manager.rs       # Spawns and manages agent sessions
│   ├── session.rs       # PTY wrapper with vt100 terminal parser
│   └── detector.rs      # Detects agent additions/removals from filesystem
├── swarm/
│   ├── types.rs         # Task, Message, TeamConfig data types
│   ├── tasks.rs         # Task tracking and persistence
│   ├── messages.rs      # Inter-agent message store
│   └── watcher.rs       # Filesystem watcher for team state changes
├── input/
│   └── handler.rs       # Routes keystrokes between dashboard and terminal modes
└── ui/
    ├── layout.rs        # Main 5-panel grid layout
    ├── theme.rs         # Color and style definitions
    ├── terminal_view.rs # Focused agent PTY output display
    ├── agent_list.rs    # Agent list sidebar
    ├── task_board.rs    # Task status sidebar
    ├── message_feed.rs  # Message feed sidebar
    ├── log_viewer.rs    # System log panel
    └── help_overlay.rs  # Help modal overlay
```

## Development

### Build

```bash
cargo build
```

### Run in development

```bash
cargo run -- --demo
```

### Release build

```bash
cargo build --release
```

## License

MIT
