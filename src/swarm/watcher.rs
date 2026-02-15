use std::path::PathBuf;
use std::sync::mpsc as std_mpsc;

use color_eyre::Result;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::mpsc;

use crate::agent::detector::AgentDetector;
use crate::app::{AppEvent, SwarmUpdate};
use crate::swarm::types::{Message, Task};

/// Watches the Claude Code filesystem for swarm state changes
pub struct SwarmWatcher {
    _watcher: RecommendedWatcher,
    _team_dir: PathBuf,
    _tasks_dir: PathBuf,
}

impl SwarmWatcher {
    pub fn new(team_name: &str, event_tx: mpsc::UnboundedSender<AppEvent>) -> Result<Self> {
        let home = dirs::home_dir().ok_or_else(|| color_eyre::eyre::eyre!("No home directory"))?;
        let claude_dir = home.join(".claude");
        let team_dir = claude_dir.join("teams").join(team_name);
        let tasks_dir = claude_dir.join("tasks").join(team_name);

        // Create directories if they don't exist
        std::fs::create_dir_all(&team_dir)?;
        std::fs::create_dir_all(&tasks_dir)?;

        let team_dir_clone = team_dir.clone();
        let tasks_dir_clone = tasks_dir.clone();

        let (fs_tx, fs_rx) = std_mpsc::channel::<notify::Result<Event>>();

        let mut watcher = notify::recommended_watcher(fs_tx)?;

        // Watch team and tasks directories
        watcher.watch(&team_dir, RecursiveMode::Recursive)?;
        watcher.watch(&tasks_dir, RecursiveMode::Recursive)?;

        // Spawn a thread to process filesystem events
        let event_tx_clone = event_tx.clone();
        std::thread::spawn(move || {
            let mut detector = AgentDetector::new();

            for result in fs_rx {
                match result {
                    Ok(event) => {
                        Self::process_fs_event(
                            &event,
                            &team_dir_clone,
                            &tasks_dir_clone,
                            &mut detector,
                            &event_tx_clone,
                        );
                    }
                    Err(e) => {
                        tracing::error!("Filesystem watcher error: {}", e);
                    }
                }
            }
        });

        Ok(Self {
            _watcher: watcher,
            _team_dir: team_dir,
            _tasks_dir: tasks_dir,
        })
    }

    fn process_fs_event(
        event: &Event,
        team_dir: &PathBuf,
        tasks_dir: &PathBuf,
        detector: &mut AgentDetector,
        event_tx: &mpsc::UnboundedSender<AppEvent>,
    ) {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) => {
                for path in &event.paths {
                    // Check if it's a team config change
                    if path.ends_with("config.json") && path.starts_with(team_dir.as_path()) {
                        if let Ok((added, removed)) = detector.detect_changes(path) {
                            for name in added {
                                let _ = event_tx.send(AppEvent::SwarmUpdate(
                                    SwarmUpdate::AgentAdded {
                                        name,
                                        role: "Worker".to_string(),
                                    },
                                ));
                            }
                            for name in removed {
                                let _ = event_tx.send(AppEvent::SwarmUpdate(
                                    SwarmUpdate::AgentRemoved { name },
                                ));
                            }
                        }
                        let _ = event_tx
                            .send(AppEvent::SwarmUpdate(SwarmUpdate::ConfigChanged));
                    }

                    // Check if it's a task file update
                    if path.starts_with(tasks_dir.as_path())
                        && path
                            .extension()
                            .map_or(false, |ext| ext == "json")
                    {
                        if let Ok(content) = std::fs::read_to_string(path) {
                            if let Ok(task) = serde_json::from_str::<Task>(&content) {
                                let _ = event_tx.send(AppEvent::SwarmUpdate(
                                    SwarmUpdate::TaskUpdated(task),
                                ));
                            }
                        }
                    }

                    // Check if it's a message file
                    if path.starts_with(team_dir.as_path())
                        && path
                            .parent()
                            .and_then(|p| p.file_name())
                            .map_or(false, |n| n == "messages")
                    {
                        if let Ok(content) = std::fs::read_to_string(path) {
                            if let Ok(msg) = serde_json::from_str::<Message>(&content) {
                                let _ = event_tx.send(AppEvent::SwarmUpdate(
                                    SwarmUpdate::MessageReceived(msg),
                                ));
                            }
                        }
                    }
                }
            }
            EventKind::Remove(_) => {
                // Handle agent removal or file deletion
                for path in &event.paths {
                    if path.ends_with("config.json") && path.starts_with(team_dir.as_path()) {
                        let _ = event_tx
                            .send(AppEvent::SwarmUpdate(SwarmUpdate::ConfigChanged));
                    }
                }
            }
            _ => {}
        }
    }
}
