use std::time::Duration;

use color_eyre::Result;
use crossterm::event::{self, Event, KeyEvent};
use ratatui::Frame;
use tokio::sync::mpsc;

use crate::agent::manager::AgentManager;
use crate::config::{CliArgs, FocusPanel, InputMode};
use crate::input::handler::InputHandler;
use crate::swarm::messages::MessageStore;
use crate::swarm::tasks::TaskStore;
use crate::swarm::watcher::SwarmWatcher;
use crate::ui::layout::render_layout;
use crate::ui::log_viewer::LogStore;

/// Events that flow through the application
#[derive(Debug)]
pub enum AppEvent {
    /// A key was pressed
    Key(KeyEvent),
    /// Terminal was resized
    Resize(u16, u16),
    /// An agent produced PTY output
    AgentOutput { agent_id: String, data: Vec<u8> },
    /// Swarm filesystem event
    SwarmUpdate(SwarmUpdate),
    /// Tick for periodic updates
    Tick,
}

#[derive(Debug)]
pub enum SwarmUpdate {
    AgentAdded { name: String, role: String },
    AgentRemoved { name: String },
    TaskUpdated(crate::swarm::types::Task),
    MessageReceived(crate::swarm::types::Message),
    ConfigChanged,
}

pub struct App {
    pub args: CliArgs,
    pub input_mode: InputMode,
    pub focus: FocusPanel,
    pub agent_manager: AgentManager,
    pub task_store: TaskStore,
    pub message_store: MessageStore,
    pub log_store: LogStore,
    pub show_help: bool,
    pub should_quit: bool,
    pub event_tx: mpsc::UnboundedSender<AppEvent>,
    event_rx: mpsc::UnboundedReceiver<AppEvent>,
    watcher: Option<SwarmWatcher>,
}

impl App {
    pub async fn new(args: CliArgs) -> Result<Self> {
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        let agent_manager = AgentManager::new(event_tx.clone());
        let task_store = TaskStore::new();
        let message_store = MessageStore::new();
        let log_store = LogStore::new();

        Ok(Self {
            args,
            input_mode: InputMode::Dashboard,
            focus: FocusPanel::TerminalView,
            agent_manager,
            task_store,
            message_store,
            log_store,
            show_help: false,
            should_quit: false,
            event_tx,
            event_rx,
            watcher: None,
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        let mut terminal = ratatui::init();
        // Enable mouse support
        crossterm::execute!(
            std::io::stdout(),
            crossterm::event::EnableMouseCapture
        )?;

        // Spawn initial agents based on CLI args
        self.spawn_initial_agents().await?;

        // Start the filesystem watcher
        self.start_watcher()?;

        // Spawn the crossterm event reader
        let tx = self.event_tx.clone();
        tokio::spawn(async move {
            loop {
                if event::poll(Duration::from_millis(50)).unwrap_or(false) {
                    if let Ok(ev) = event::read() {
                        match ev {
                            Event::Key(key) => {
                                let _ = tx.send(AppEvent::Key(key));
                            }
                            Event::Resize(w, h) => {
                                let _ = tx.send(AppEvent::Resize(w, h));
                            }
                            _ => {}
                        }
                    }
                }
                // Small yield to not spin
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        });

        // Spawn tick timer
        let tx = self.event_tx.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(100));
            loop {
                interval.tick().await;
                if tx.send(AppEvent::Tick).is_err() {
                    break;
                }
            }
        });

        // Main event loop
        loop {
            // Render
            terminal.draw(|frame| self.render(frame))?;

            // Handle events
            if let Some(event) = self.event_rx.recv().await {
                self.handle_event(event).await?;
            }

            if self.should_quit {
                break;
            }
        }

        // Cleanup
        self.agent_manager.shutdown_all().await;
        crossterm::execute!(
            std::io::stdout(),
            crossterm::event::DisableMouseCapture
        )?;
        ratatui::restore();

        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        render_layout(frame, self);
    }

    async fn handle_event(&mut self, event: AppEvent) -> Result<()> {
        match event {
            AppEvent::Key(key) => {
                InputHandler::handle_key(self, key).await?;
            }
            AppEvent::Resize(width, height) => {
                self.agent_manager.resize_all(width, height);
            }
            AppEvent::AgentOutput { agent_id, data } => {
                self.agent_manager.process_output(&agent_id, &data);
                // Also log the output
                if let Some(agent) = self.agent_manager.get_agent(&agent_id) {
                    self.log_store.add_raw(&agent.name, &data);
                }
            }
            AppEvent::SwarmUpdate(update) => {
                self.handle_swarm_update(update).await?;
            }
            AppEvent::Tick => {
                // Periodic updates (e.g., refresh agent status indicators)
            }
        }
        Ok(())
    }

    async fn handle_swarm_update(&mut self, update: SwarmUpdate) -> Result<()> {
        match update {
            SwarmUpdate::AgentAdded { name, role } => {
                tracing::info!("New agent detected: {} ({})", name, role);
                self.log_store.add_system(&format!("New agent joined: {} ({})", name, role));
                let cmd = self.args.command.as_deref().unwrap_or("claude");
                self.agent_manager
                    .spawn_agent(&name, &role, cmd, &self.args.team)
                    .await?;
            }
            SwarmUpdate::AgentRemoved { name } => {
                tracing::info!("Agent removed: {}", name);
                self.log_store.add_system(&format!("Agent left: {}", name));
                self.agent_manager.remove_agent(&name);
            }
            SwarmUpdate::TaskUpdated(task) => {
                self.task_store.upsert(task);
            }
            SwarmUpdate::MessageReceived(msg) => {
                self.log_store.add_system(&format!(
                    "{} -> {}: {}",
                    msg.from,
                    msg.to,
                    msg.content.chars().take(80).collect::<String>()
                ));
                self.message_store.add(msg);
            }
            SwarmUpdate::ConfigChanged => {
                tracing::info!("Team config changed");
            }
        }
        Ok(())
    }

    async fn spawn_initial_agents(&mut self) -> Result<()> {
        let cmd = self.args.command.as_deref().unwrap_or("claude");

        if self.args.demo {
            let count = if self.args.agents > 0 {
                self.args.agents
            } else {
                3
            };
            let roles = ["Lead", "Backend", "Frontend", "Tests", "DevOps"];
            for i in 0..count {
                let role = roles.get(i).unwrap_or(&"Worker");
                let name = format!("agent-{}", i);
                self.agent_manager
                    .spawn_agent(&name, role, cmd, &self.args.team)
                    .await?;
                self.log_store
                    .add_system(&format!("Spawned {} agent: {}", role, name));
            }
        } else if self.args.agents > 0 {
            for i in 0..self.args.agents {
                let name = format!("agent-{}", i);
                let role = if i == 0 { "Lead" } else { "Worker" };
                self.agent_manager
                    .spawn_agent(&name, role, cmd, &self.args.team)
                    .await?;
                self.log_store
                    .add_system(&format!("Spawned {} agent: {}", role, name));
            }
        }

        Ok(())
    }

    fn start_watcher(&mut self) -> Result<()> {
        let team_name = if let Some(ref attach) = self.args.attach {
            attach.clone()
        } else {
            self.args.team.clone()
        };

        match SwarmWatcher::new(&team_name, self.event_tx.clone()) {
            Ok(watcher) => {
                self.watcher = Some(watcher);
                tracing::info!("Started filesystem watcher for team: {}", team_name);
            }
            Err(e) => {
                tracing::warn!("Could not start filesystem watcher: {}", e);
                self.log_store.add_system(&format!(
                    "Warning: filesystem watcher unavailable ({})",
                    e
                ));
            }
        }
        Ok(())
    }
}
