use std::collections::HashMap;

use color_eyre::Result;
use tokio::sync::mpsc;

use super::session::AgentSession;
use crate::app::AppEvent;

/// Manages all agent sessions
pub struct AgentManager {
    agents: HashMap<String, AgentSession>,
    /// Ordered list of agent IDs for stable iteration
    agent_order: Vec<String>,
    /// Currently selected agent index
    pub selected_index: usize,
    event_tx: mpsc::UnboundedSender<AppEvent>,
    next_id: usize,
}

impl AgentManager {
    pub fn new(event_tx: mpsc::UnboundedSender<AppEvent>) -> Self {
        Self {
            agents: HashMap::new(),
            agent_order: Vec::new(),
            selected_index: 0,
            event_tx,
            next_id: 0,
        }
    }

    /// Spawn a new agent with the given parameters
    pub async fn spawn_agent(
        &mut self,
        name: &str,
        role: &str,
        command: &str,
        team_name: &str,
    ) -> Result<String> {
        let id = format!("agent-{}", self.next_id);
        self.next_id += 1;

        let session = AgentSession::spawn(
            &id,
            name,
            role,
            command,
            team_name,
            24, // default rows
            80, // default cols
            self.event_tx.clone(),
        )?;

        self.agent_order.push(id.clone());
        self.agents.insert(id.clone(), session);

        tracing::info!("Spawned agent {} ({}) as {}", name, role, id);
        Ok(id)
    }

    /// Get the currently selected/focused agent
    pub fn focused_agent(&self) -> Option<&AgentSession> {
        self.agent_order
            .get(self.selected_index)
            .and_then(|id| self.agents.get(id))
    }

    /// Get a mutable reference to the focused agent
    pub fn focused_agent_mut(&mut self) -> Option<&mut AgentSession> {
        let id = self.agent_order.get(self.selected_index)?.clone();
        self.agents.get_mut(&id)
    }

    /// Get agent by ID
    pub fn get_agent(&self, id: &str) -> Option<&AgentSession> {
        self.agents.get(id)
    }

    /// Process PTY output for a specific agent
    pub fn process_output(&mut self, agent_id: &str, data: &[u8]) {
        if data.is_empty() {
            // EOF - agent process exited
            if let Some(agent) = self.agents.get_mut(agent_id) {
                agent.mark_dead();
            }
            return;
        }
        // Data is already fed to parser in the session's reader task
    }

    /// Send keyboard input to the focused agent
    pub fn write_to_focused(&mut self, data: &[u8]) -> Result<()> {
        if let Some(agent) = self.focused_agent_mut() {
            agent.write_input(data)?;
        }
        Ok(())
    }

    /// Select next agent
    pub fn select_next(&mut self) {
        if !self.agent_order.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.agent_order.len();
        }
    }

    /// Select previous agent
    pub fn select_prev(&mut self) {
        if !self.agent_order.is_empty() {
            self.selected_index = if self.selected_index == 0 {
                self.agent_order.len() - 1
            } else {
                self.selected_index - 1
            };
        }
    }

    /// Select agent by index (1-based, from keyboard number keys)
    pub fn select_by_number(&mut self, num: usize) {
        if num > 0 && num <= self.agent_order.len() {
            self.selected_index = num - 1;
        }
    }

    /// Get all agents in order
    pub fn agents_ordered(&self) -> Vec<&AgentSession> {
        self.agent_order
            .iter()
            .filter_map(|id| self.agents.get(id))
            .collect()
    }

    /// Number of agents
    pub fn count(&self) -> usize {
        self.agents.len()
    }

    /// Remove an agent by name
    pub fn remove_agent(&mut self, name: &str) {
        let id_to_remove: Option<String> = self
            .agents
            .iter()
            .find(|(_, a)| a.name == name)
            .map(|(id, _)| id.clone());

        if let Some(id) = id_to_remove {
            self.agents.remove(&id);
            self.agent_order.retain(|x| x != &id);
            if self.selected_index >= self.agent_order.len() && !self.agent_order.is_empty() {
                self.selected_index = self.agent_order.len() - 1;
            }
        }
    }

    /// Resize all agent PTYs
    pub fn resize_all(&mut self, cols: u16, rows: u16) {
        for agent in self.agents.values_mut() {
            agent.resize(cols, rows);
        }
    }

    /// Shutdown all agents gracefully
    pub async fn shutdown_all(&mut self) {
        tracing::info!("Shutting down all agents");
        self.agents.clear();
        self.agent_order.clear();
    }
}
