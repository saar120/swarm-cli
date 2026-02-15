use std::path::Path;

use color_eyre::Result;

use super::types::Message;

/// Stores inter-agent messages
pub struct MessageStore {
    messages: Vec<Message>,
    max_messages: usize,
}

impl MessageStore {
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
            max_messages: 1000,
        }
    }

    /// Add a new message
    pub fn add(&mut self, msg: Message) {
        self.messages.push(msg);
        // Trim old messages if we exceed the limit
        if self.messages.len() > self.max_messages {
            self.messages.drain(0..self.messages.len() - self.max_messages);
        }
    }

    /// Get all messages
    pub fn all(&self) -> &[Message] {
        &self.messages
    }

    /// Get recent messages (last N)
    pub fn recent(&self, count: usize) -> &[Message] {
        let start = self.messages.len().saturating_sub(count);
        &self.messages[start..]
    }

    /// Load messages from a directory of JSON files
    pub fn load_from_dir(&mut self, dir: &Path) -> Result<()> {
        if !dir.exists() || !dir.is_dir() {
            return Ok(());
        }

        let mut entries: Vec<_> = std::fs::read_dir(dir)?
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .map_or(false, |ext| ext == "json")
            })
            .collect();

        // Sort by filename (assumes chronological naming)
        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let content = std::fs::read_to_string(entry.path())?;
            if let Ok(msg) = serde_json::from_str::<Message>(&content) {
                self.add(msg);
            }
        }

        Ok(())
    }
}
