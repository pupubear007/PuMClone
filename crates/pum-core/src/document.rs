use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Topology {
    Linear,
    Circular,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Alphabet {
    Dna,
    Rna,
    Protein,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strand {
    Forward = 1,
    Reverse = -1,
}

impl Serialize for Strand {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i8(self.as_i8())
    }
}

impl<'de> Deserialize<'de> for Strand {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let v = i8::deserialize(deserializer)?;
        match v {
            1 => Ok(Strand::Forward),
            -1 => Ok(Strand::Reverse),
            _ => Err(serde::de::Error::custom("strand must be 1 or -1")),
        }
    }
}

impl Strand {
    pub fn as_i8(self) -> i8 {
        match self {
            Strand::Forward => 1,
            Strand::Reverse => -1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureSegment {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    pub id: String,
    pub feature_type: String,
    pub start: usize,
    pub end: usize,
    pub strand: Strand,
    pub label: String,
    pub color: String,
    pub qualifiers: std::collections::HashMap<String, String>,
    /// Non-empty for join()/origin-spanning features; each segment is [start, end) half-open.
    #[serde(default)]
    pub segments: Vec<FeatureSegment>,
}

impl Feature {
    pub fn display_segments(&self, seq_len: usize) -> Vec<FeatureSegment> {
        if !self.segments.is_empty() {
            return self.segments.clone();
        }
        if self.end >= self.start {
            vec![FeatureSegment {
                start: self.start,
                end: self.end,
            }]
        } else {
            vec![
                FeatureSegment {
                    start: self.start,
                    end: seq_len,
                },
                FeatureSegment { start: 0, end: self.end },
            ]
        }
    }
}

impl Feature {
    pub fn new(
        feature_type: impl Into<String>,
        start: usize,
        end: usize,
        strand: Strand,
        label: impl Into<String>,
    ) -> Self {
        let feature_type = feature_type.into();
        Self {
            id: Uuid::new_v4().to_string(),
            color: feature_color(&feature_type),
            feature_type,
            start,
            end,
            strand,
            label: label.into(),
            qualifiers: std::collections::HashMap::new(),
            segments: Vec::new(),
        }
    }
}

fn feature_color(feature_type: &str) -> String {
    match feature_type.to_lowercase().as_str() {
        "cds" => "#4A90D9".into(),
        "promoter" => "#E85D75".into(),
        "terminator" => "#7B68EE".into(),
        "rep_origin" | "origin" | "ori" => "#F5A623".into(),
        "misc_feature" => "#8B9DC3".into(),
        "primer_bind" => "#50C878".into(),
        "regulatory" => "#FF6B9D".into(),
        _ => "#6C8EBF".into(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceDocument {
    pub id: String,
    pub name: String,
    pub topology: Topology,
    pub alphabet: Alphabet,
    pub sequence: String,
    pub features: Vec<Feature>,
    pub metadata: std::collections::HashMap<String, String>,
    pub parent_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl SequenceDocument {
    pub fn new(name: impl Into<String>, sequence: impl Into<String>, topology: Topology) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            topology,
            alphabet: Alphabet::Dna,
            sequence: normalize_sequence(&sequence.into()),
            features: Vec::new(),
            metadata: std::collections::HashMap::new(),
            parent_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn length(&self) -> usize {
        self.sequence.len()
    }

    pub fn gc_content(&self) -> f64 {
        if self.sequence.is_empty() {
            return 0.0;
        }
        let gc = self
            .sequence
            .chars()
            .filter(|c| matches!(c, 'G' | 'C' | 'g' | 'c'))
            .count();
        (gc as f64 / self.sequence.len() as f64) * 100.0
    }

    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }

    pub fn is_dna(&self) -> bool {
        self.alphabet == Alphabet::Dna
    }
}

pub fn normalize_sequence(seq: &str) -> String {
    seq.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

pub fn reverse_complement(seq: &str) -> String {
    seq.chars()
        .rev()
        .map(|c| match c.to_ascii_uppercase() {
            'A' => 'T',
            'T' => 'A',
            'G' => 'C',
            'C' => 'G',
            'N' => 'N',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_complement_works() {
        assert_eq!(reverse_complement("ATGC"), "GCAT");
    }
}