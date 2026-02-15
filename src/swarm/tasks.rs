use std::collections::HashMap;
use std::path::Path;

use color_eyre::Result;

use super::types::{Task, TaskStatus};

/// Stores and tracks tasks for the swarm
pub struct TaskStore {
    tasks: Vec<Task>,
    tasks_by_id: HashMap<String, usize>,
}

impl TaskStore {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            tasks_by_id: HashMap::new(),
        }
    }

    /// Insert or update a task
    pub fn upsert(&mut self, task: Task) {
        if let Some(&idx) = self.tasks_by_id.get(&task.id) {
            self.tasks[idx] = task;
        } else {
            let idx = self.tasks.len();
            self.tasks_by_id.insert(task.id.clone(), idx);
            self.tasks.push(task);
        }
    }

    /// Get all tasks in order
    pub fn all(&self) -> &[Task] {
        &self.tasks
    }

    /// Count of completed tasks
    pub fn completed_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Completed)
            .count()
    }

    /// Total task count
    pub fn total_count(&self) -> usize {
        self.tasks.len()
    }

    /// Load tasks from a JSON file
    pub fn load_from_file(&mut self, path: &Path) -> Result<()> {
        if !path.exists() {
            return Ok(());
        }

        let content = std::fs::read_to_string(path)?;

        // Try parsing as array of tasks
        if let Ok(tasks) = serde_json::from_str::<Vec<Task>>(&content) {
            for task in tasks {
                self.upsert(task);
            }
        }
        // Try parsing as a single task object
        else if let Ok(task) = serde_json::from_str::<Task>(&content) {
            self.upsert(task);
        }
        // Try parsing as a map of tasks
        else if let Ok(map) = serde_json::from_str::<HashMap<String, Task>>(&content) {
            for (_, task) in map {
                self.upsert(task);
            }
        }

        Ok(())
    }
}
