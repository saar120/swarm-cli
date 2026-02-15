use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Status of a task in the swarm
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Blocked,
}

impl std::fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskStatus::Pending => write!(f, "..."),
            TaskStatus::InProgress => write!(f, ">>>"),
            TaskStatus::Completed => write!(f, " ok"),
            TaskStatus::Failed => write!(f, "ERR"),
            TaskStatus::Blocked => write!(f, "BLK"),
        }
    }
}

impl TaskStatus {
    pub fn icon(&self) -> &str {
        match self {
            TaskStatus::Pending => "\u{2026}",   // …
            TaskStatus::InProgress => "\u{27F3}", // ⟳
            TaskStatus::Completed => "\u{2713}",  // ✓
            TaskStatus::Failed => "\u{2717}",     // ✗
            TaskStatus::Blocked => "\u{25CB}",    // ○
        }
    }
}

/// A task tracked in the swarm
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub status: TaskStatus,
    #[serde(default)]
    pub assignee: Option<String>,
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub description: Option<String>,
}

/// A message between agents
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub from: String,
    pub to: String,
    pub content: String,
    #[serde(default = "Utc::now")]
    pub timestamp: DateTime<Utc>,
}

/// Team configuration as found in ~/.claude/teams/{name}/config.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamConfig {
    pub name: String,
    #[serde(default)]
    pub members: Vec<TeamMember>,
    #[serde(default)]
    pub agents: Vec<TeamMember>,
}

/// A member of a team
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamMember {
    pub name: String,
    #[serde(default = "default_role")]
    pub role: String,
    #[serde(default)]
    pub status: Option<String>,
}

fn default_role() -> String {
    "Worker".to_string()
}
