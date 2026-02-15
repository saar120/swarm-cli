use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::App;
use crate::config::{FocusPanel, InputMode};

pub struct InputHandler;

impl InputHandler {
    /// Route a key event based on current input mode
    pub async fn handle_key(app: &mut App, key: KeyEvent) -> Result<()> {
        // Global keybindings (work in any mode)
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('c') => {
                    app.should_quit = true;
                    return Ok(());
                }
                _ => {}
            }
        }

        match app.input_mode {
            InputMode::Dashboard => Self::handle_dashboard_key(app, key).await,
            InputMode::Terminal => Self::handle_terminal_key(app, key).await,
        }
    }

    /// Handle keys in dashboard mode (navigation, commands)
    async fn handle_dashboard_key(app: &mut App, key: KeyEvent) -> Result<()> {
        match key.code {
            // Quit
            KeyCode::Char('q') => {
                app.should_quit = true;
            }

            // Switch to terminal mode
            KeyCode::Enter | KeyCode::Char('i') => {
                if app.focus == FocusPanel::TerminalView {
                    app.input_mode = InputMode::Terminal;
                }
            }

            // Tab cycles focus between panels
            KeyCode::Tab => {
                app.focus = app.focus.next();
            }
            KeyCode::BackTab => {
                // Reverse cycle
                app.focus = match app.focus {
                    FocusPanel::AgentList => FocusPanel::LogViewer,
                    FocusPanel::TerminalView => FocusPanel::AgentList,
                    FocusPanel::LogViewer => FocusPanel::TerminalView,
                    FocusPanel::TaskBoard => FocusPanel::TerminalView,
                    FocusPanel::MessageFeed => FocusPanel::TaskBoard,
                };
            }

            // Agent navigation
            KeyCode::Char('j') | KeyCode::Down => {
                if app.focus == FocusPanel::AgentList {
                    app.agent_manager.select_next();
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if app.focus == FocusPanel::AgentList {
                    app.agent_manager.select_prev();
                }
            }

            // Number keys to jump to agent
            KeyCode::Char(c @ '1'..='9') => {
                let num = c.to_digit(10).unwrap() as usize;
                app.agent_manager.select_by_number(num);
                app.focus = FocusPanel::TerminalView;
            }

            // Help overlay
            KeyCode::Char('?') => {
                app.show_help = !app.show_help;
            }

            // Full-screen toggle for terminal
            KeyCode::Char('f') => {
                // Toggle between full-screen terminal and normal layout
                // Handled in the layout renderer based on state
            }

            // Focus specific panels
            KeyCode::Char('l') | KeyCode::Char('L') => {
                app.focus = FocusPanel::LogViewer;
            }
            KeyCode::Char('t') | KeyCode::Char('T') => {
                app.focus = FocusPanel::AgentList;
            }

            _ => {}
        }

        Ok(())
    }

    /// Handle keys in terminal mode (pass-through to PTY)
    async fn handle_terminal_key(app: &mut App, key: KeyEvent) -> Result<()> {
        // Escape returns to dashboard mode
        if key.code == KeyCode::Esc {
            app.input_mode = InputMode::Dashboard;
            return Ok(());
        }

        // Convert key event to bytes and send to PTY
        let bytes = key_event_to_bytes(&key);
        if !bytes.is_empty() {
            app.agent_manager.write_to_focused(&bytes)?;
        }

        Ok(())
    }
}

/// Convert a crossterm KeyEvent to bytes suitable for writing to a PTY
fn key_event_to_bytes(key: &KeyEvent) -> Vec<u8> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);

    match key.code {
        KeyCode::Char(c) => {
            if ctrl {
                // Ctrl+A through Ctrl+Z
                let byte = (c as u8).wrapping_sub(b'a').wrapping_add(1);
                if alt {
                    vec![0x1b, byte]
                } else {
                    vec![byte]
                }
            } else if alt {
                vec![0x1b, c as u8]
            } else {
                let mut buf = [0u8; 4];
                let s = c.encode_utf8(&mut buf);
                s.as_bytes().to_vec()
            }
        }
        KeyCode::Enter => vec![b'\r'],
        KeyCode::Backspace => vec![0x7f],
        KeyCode::Tab => vec![b'\t'],
        KeyCode::Esc => vec![0x1b],
        KeyCode::Up => vec![0x1b, b'[', b'A'],
        KeyCode::Down => vec![0x1b, b'[', b'B'],
        KeyCode::Right => vec![0x1b, b'[', b'C'],
        KeyCode::Left => vec![0x1b, b'[', b'D'],
        KeyCode::Home => vec![0x1b, b'[', b'H'],
        KeyCode::End => vec![0x1b, b'[', b'F'],
        KeyCode::PageUp => vec![0x1b, b'[', b'5', b'~'],
        KeyCode::PageDown => vec![0x1b, b'[', b'6', b'~'],
        KeyCode::Delete => vec![0x1b, b'[', b'3', b'~'],
        KeyCode::Insert => vec![0x1b, b'[', b'2', b'~'],
        KeyCode::F(n) => match n {
            1 => vec![0x1b, b'O', b'P'],
            2 => vec![0x1b, b'O', b'Q'],
            3 => vec![0x1b, b'O', b'R'],
            4 => vec![0x1b, b'O', b'S'],
            5 => vec![0x1b, b'[', b'1', b'5', b'~'],
            6 => vec![0x1b, b'[', b'1', b'7', b'~'],
            7 => vec![0x1b, b'[', b'1', b'8', b'~'],
            8 => vec![0x1b, b'[', b'1', b'9', b'~'],
            9 => vec![0x1b, b'[', b'2', b'0', b'~'],
            10 => vec![0x1b, b'[', b'2', b'1', b'~'],
            11 => vec![0x1b, b'[', b'2', b'3', b'~'],
            12 => vec![0x1b, b'[', b'2', b'4', b'~'],
            _ => vec![],
        },
        _ => vec![],
    }
}
