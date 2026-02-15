use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

use color_eyre::eyre::eyre;
use color_eyre::Result;
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};
use tokio::sync::mpsc;

use crate::app::AppEvent;

/// A single agent session: PTY process + vt100 terminal parser + metadata
pub struct AgentSession {
    pub id: String,
    pub name: String,
    pub role: String,
    pub parser: Arc<Mutex<vt100::Parser>>,
    master: Option<Box<dyn MasterPty + Send>>,
    writer: Option<Box<dyn Write + Send>>,
    pub is_alive: bool,
    pub rows: u16,
    pub cols: u16,
}

impl AgentSession {
    /// Create a new agent session and spawn the PTY process
    pub fn spawn(
        id: &str,
        name: &str,
        role: &str,
        command: &str,
        team_name: &str,
        rows: u16,
        cols: u16,
        event_tx: mpsc::UnboundedSender<AppEvent>,
    ) -> Result<Self> {
        let pty_system = native_pty_system();

        let pty_size = PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };

        let pair = pty_system
            .openpty(pty_size)
            .map_err(|e| eyre!("Failed to open PTY: {}", e))?;

        let mut cmd = CommandBuilder::new(command);
        cmd.env("CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS", "1");
        cmd.env("CLAUDE_CODE_TEAM_NAME", team_name);
        cmd.env("CLAUDE_CODE_AGENT_NAME", name);
        cmd.env("TERM", "xterm-256color");

        let _child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|e| eyre!("Failed to spawn command '{}': {}", command, e))?;
        drop(pair.slave);

        let parser = Arc::new(Mutex::new(vt100::Parser::new(rows, cols, 1000)));

        // Get a reader for the PTY output
        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| eyre!("Failed to clone PTY reader: {}", e))?;
        // Get a writer for sending input to the PTY
        let writer = pair
            .master
            .take_writer()
            .map_err(|e| eyre!("Failed to take PTY writer: {}", e))?;

        // Spawn async task to read PTY output
        let agent_id = id.to_string();
        let parser_clone = parser.clone();
        tokio::task::spawn_blocking(move || {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        // EOF - process exited
                        let _ = event_tx.send(AppEvent::AgentOutput {
                            agent_id: agent_id.clone(),
                            data: Vec::new(),
                        });
                        break;
                    }
                    Ok(n) => {
                        let data = buf[..n].to_vec();
                        // Feed data into vt100 parser
                        if let Ok(mut p) = parser_clone.lock() {
                            p.process(&data);
                        }
                        // Also send to app for logging
                        let _ = event_tx.send(AppEvent::AgentOutput {
                            agent_id: agent_id.clone(),
                            data,
                        });
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(Self {
            id: id.to_string(),
            name: name.to_string(),
            role: role.to_string(),
            parser,
            master: Some(pair.master),
            writer: Some(writer),
            is_alive: true,
            rows,
            cols,
        })
    }

    /// Write input data to the PTY (forwards keystrokes to the agent)
    pub fn write_input(&mut self, data: &[u8]) -> Result<()> {
        if let Some(ref mut writer) = self.writer {
            writer.write_all(data)?;
            writer.flush()?;
        }
        Ok(())
    }

    /// Resize the PTY and parser
    pub fn resize(&mut self, cols: u16, rows: u16) {
        self.cols = cols;
        self.rows = rows;

        if let Some(ref master) = self.master {
            let _ = master.resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            });
        }

        if let Ok(mut parser) = self.parser.lock() {
            parser.set_size(rows, cols);
        }
    }

    /// Mark the agent as dead (PTY closed)
    pub fn mark_dead(&mut self) {
        self.is_alive = false;
    }
}

impl Drop for AgentSession {
    fn drop(&mut self) {
        self.writer.take();
        self.master.take();
    }
}
