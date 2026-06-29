use pum_core::{SequenceDocument, Topology};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FastaError {
    #[error("empty FASTA content")]
    Empty,
    #[error("invalid FASTA format")]
    InvalidFormat,
}

pub fn parse_fasta(content: &str) -> Result<Vec<SequenceDocument>, FastaError> {
    let mut docs = Vec::new();
    let mut name = String::new();
    let mut sequence = String::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(header) = line.strip_prefix('>') {
            if !name.is_empty() && !sequence.is_empty() {
                docs.push(SequenceDocument::new(name.clone(), sequence.clone(), Topology::Linear));
            }
            name = header.trim().to_string();
            sequence.clear();
        } else {
            sequence.push_str(line);
        }
    }

    if !name.is_empty() && !sequence.is_empty() {
        docs.push(SequenceDocument::new(name, sequence, Topology::Linear));
    }

    if docs.is_empty() {
        return Err(FastaError::Empty);
    }

    Ok(docs)
}

pub fn write_fasta(doc: &SequenceDocument) -> String {
    let mut out = format!(">{}\n", doc.name);
    let seq = &doc.sequence;
    for chunk in seq.as_bytes().chunks(80) {
        out.push_str(std::str::from_utf8(chunk).unwrap_or(""));
        out.push('\n');
    }
    out
}

pub fn write_fasta_many(docs: &[SequenceDocument]) -> String {
    docs.iter().map(write_fasta).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fasta_round_trip() {
        let original = SequenceDocument::new("test-seq", "ATGCATGCATGC", Topology::Linear);
        let written = write_fasta(&original);
        let parsed = parse_fasta(&written).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].sequence, original.sequence);
        assert_eq!(parsed[0].name, original.name);
    }
}