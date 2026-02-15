use std::collections::HashSet;
use std::path::Path;

use color_eyre::Result;

/// Detects new agents from filesystem events by diffing known agents
/// against what's found in the team config directory
pub struct AgentDetector {
    known_agents: HashSet<String>,
}

impl AgentDetector {
    pub fn new() -> Self {
        Self {
            known_agents: HashSet::new(),
        }
    }

    /// Check for new or removed agents given a team config path
    /// Returns (added, removed) agent names
    pub fn detect_changes(&mut self, config_path: &Path) -> Result<(Vec<String>, Vec<String>)> {
        let current_agents = self.read_agents_from_config(config_path)?;

        let added: Vec<String> = current_agents
            .difference(&self.known_agents)
            .cloned()
            .collect();

        let removed: Vec<String> = self
            .known_agents
            .difference(&current_agents)
            .cloned()
            .collect();

        self.known_agents = current_agents;

        Ok((added, removed))
    }

    /// Register an agent as known (e.g., when spawned manually)
    pub fn register(&mut self, name: &str) {
        self.known_agents.insert(name.to_string());
    }

    fn read_agents_from_config(&self, config_path: &Path) -> Result<HashSet<String>> {
        let mut agents = HashSet::new();

        if !config_path.exists() {
            return Ok(agents);
        }

        let content = std::fs::read_to_string(config_path)?;
        if let Ok(config) = serde_json::from_str::<serde_json::Value>(&content) {
            // Look for members/agents array in the config
            if let Some(members) = config.get("members").and_then(|v| v.as_array()) {
                for member in members {
                    if let Some(name) = member.get("name").and_then(|v| v.as_str()) {
                        agents.insert(name.to_string());
                    }
                }
            }
            if let Some(agents_arr) = config.get("agents").and_then(|v| v.as_array()) {
                for agent in agents_arr {
                    if let Some(name) = agent.get("name").and_then(|v| v.as_str()) {
                        agents.insert(name.to_string());
                    }
                }
            }
        }

        Ok(agents)
    }
}
