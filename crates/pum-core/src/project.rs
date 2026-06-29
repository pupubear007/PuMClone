use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::document::SequenceDocument;
use crate::history::{HistoryEvent, HistoryLog};

const MAX_SNAPSHOTS: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub sequences: Vec<SequenceDocument>,
}

impl Project {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            created_at: Utc::now(),
            sequences: Vec::new(),
        }
    }

    pub fn add_sequence(&mut self, doc: SequenceDocument) {
        self.sequences.push(doc);
    }

    pub fn get_sequence(&self, id: &str) -> Option<&SequenceDocument> {
        self.sequences.iter().find(|s| s.id == id)
    }

    pub fn get_sequence_mut(&mut self, id: &str) -> Option<&mut SequenceDocument> {
        self.sequences.iter_mut().find(|s| s.id == id)
    }

    pub fn remove_sequence(&mut self, id: &str) -> Option<SequenceDocument> {
        if let Some(pos) = self.sequences.iter().position(|s| s.id == id) {
            Some(self.sequences.remove(pos))
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedProject {
    pub version: u32,
    pub project: Project,
    pub history: Vec<HistoryEvent>,
}

impl SavedProject {
    pub fn current(project: Project, history: &[HistoryEvent]) -> Self {
        Self {
            version: 1,
            project,
            history: history.to_vec(),
        }
    }
}

#[derive(Debug)]
pub struct AppState {
    pub project: Project,
    pub history: HistoryLog,
    snapshots: Vec<serde_json::Value>,
    redo_snapshots: Vec<serde_json::Value>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        Self {
            project: Project::new("Untitled Project"),
            history: HistoryLog::new(),
            snapshots: Vec::new(),
            redo_snapshots: Vec::new(),
        }
    }

    pub fn record_change(
        &mut self,
        command: impl Into<String>,
        description: impl Into<String>,
        sequence_id: impl Into<String>,
        parameters: Value,
    ) {
        self.save_snapshot();
        self.history.push(HistoryEvent::new(
            command,
            description,
            sequence_id,
            parameters,
        ));
    }

    pub fn save_snapshot(&mut self) {
        if let Ok(json) = serde_json::to_value(&self.project) {
            self.snapshots.push(json);
            if self.snapshots.len() > MAX_SNAPSHOTS {
                let drain = self.snapshots.len() - MAX_SNAPSHOTS;
                self.snapshots.drain(0..drain);
            }
            self.redo_snapshots.clear();
        }
    }

    pub fn undo(&mut self) -> bool {
        if self.snapshots.len() <= 1 {
            return false;
        }
        if let Some(current) = self.snapshots.pop() {
            self.redo_snapshots.push(current);
        }
        if let Some(prev) = self.snapshots.last() {
            if let Ok(project) = serde_json::from_value(prev.clone()) {
                self.project = project;
                return true;
            }
        }
        false
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_snapshots.pop() {
            if let Ok(project) = serde_json::from_value(next.clone()) {
                self.project = project;
                self.snapshots.push(next);
                return true;
            }
        }
        false
    }

    pub fn can_undo(&self) -> bool {
        self.snapshots.len() > 1
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_snapshots.is_empty()
    }

    pub fn to_saved(&self) -> SavedProject {
        SavedProject::current(self.project.clone(), self.history.events())
    }

    pub fn load_saved(&mut self, saved: SavedProject) {
        self.project = saved.project;
        self.history.replace(saved.history);
        self.snapshots.clear();
        self.redo_snapshots.clear();
        self.save_snapshot();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{SequenceDocument, Topology};
    use serde_json::json;

    #[test]
    fn saved_project_round_trip_preserves_state() {
        let mut state = AppState::new();
        let seq = SequenceDocument::new("test-seq", "ATGCATGC", Topology::Circular);
        let seq_id = seq.id.clone();
        state.project.add_sequence(seq);
        state.record_change("import", "Imported sequence", &seq_id, json!({}));
        state.record_change("annotate", "Added feature", &seq_id, json!({}));

        let saved = state.to_saved();
        let json_str = serde_json::to_string(&saved).unwrap();
        let parsed: SavedProject = serde_json::from_str(&json_str).unwrap();

        let mut restored = AppState::new();
        restored.load_saved(parsed);

        assert_eq!(restored.project.sequences.len(), 1);
        assert_eq!(restored.project.sequences[0].name, "test-seq");
        assert_eq!(restored.project.sequences[0].sequence, "ATGCATGC");
        assert_eq!(restored.history.events().len(), 2);
        assert_eq!(restored.project.sequences[0].topology, Topology::Circular);
    }
}