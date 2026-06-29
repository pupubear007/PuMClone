use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEvent {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub command: String,
    pub description: String,
    pub sequence_id: String,
    pub parameters: Value,
}

impl HistoryEvent {
    pub fn new(
        command: impl Into<String>,
        description: impl Into<String>,
        sequence_id: impl Into<String>,
        parameters: Value,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            command: command.into(),
            description: description.into(),
            sequence_id: sequence_id.into(),
            parameters,
        }
    }
}

/// Append-only event log for the History tab (undo uses project snapshots).
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct HistoryLog {
    events: Vec<HistoryEvent>,
}

impl HistoryLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, event: HistoryEvent) {
        self.events.push(event);
    }

    pub fn events(&self) -> &[HistoryEvent] {
        &self.events
    }

    pub fn replace(&mut self, events: Vec<HistoryEvent>) {
        self.events = events;
    }
}