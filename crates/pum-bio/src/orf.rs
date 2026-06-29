use pum_core::{reverse_complement, Feature, Strand, Topology};
use serde::{Deserialize, Serialize};

const START_CODONS: &[&str] = &["ATG", "GTG", "TTG"];
const STOP_CODONS: &[&str] = &["TAA", "TAG", "TGA"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Orf {
    pub start: usize,
    pub end: usize,
    pub frame: i8,
    pub strand: Strand,
    pub length: usize,
    pub sequence: String,
}

pub fn find_orfs(sequence: &str, min_length: usize) -> Vec<Orf> {
    find_orfs_with_topology(sequence, min_length, Topology::Linear)
}

pub fn find_orfs_with_topology(
    sequence: &str,
    min_length: usize,
    topology: Topology,
) -> Vec<Orf> {
    let seq = sequence.to_ascii_uppercase();
    let mut orfs = Vec::new();

    for frame in 0..3 {
        find_orfs_in_frame(&seq, frame, Strand::Forward, min_length, &mut orfs);
    }

    let rc = reverse_complement(&seq);
    for frame in 0..3 {
        find_orfs_in_frame(&rc, frame, Strand::Reverse, min_length, &mut orfs);
    }

    if topology == Topology::Circular && seq.len() >= 6 {
        find_wraparound_orfs(&seq, min_length, &mut orfs);
    }

    orfs.sort_by_key(|o| o.start);
    orfs
}

/// Report all ORFs between start/stop pairs (not only longest per stop).
fn find_orfs_in_frame(
    seq: &str,
    frame: usize,
    strand: Strand,
    min_length: usize,
    orfs: &mut Vec<Orf>,
) {
    let mut i = frame;
    while i + 3 <= seq.len() {
        let codon = &seq[i..i + 3];
        if START_CODONS.contains(&codon) {
            let mut j = i + 3;
            while j + 3 <= seq.len() {
                let stop = &seq[j..j + 3];
                if STOP_CODONS.contains(&stop) {
                    push_orf(seq, i, j + 3, frame, strand, min_length, orfs);
                    i = j + 3;
                    break;
                }
                j += 3;
            }
            if j + 3 > seq.len() {
                break;
            }
        } else {
            i += 3;
        }
    }
}

fn find_wraparound_orfs(seq: &str, min_length: usize, orfs: &mut Vec<Orf>) {
    let doubled = format!("{seq}{seq}");
    for frame in 0..3 {
        let mut i = frame;
        while i + 3 <= doubled.len() {
            let codon = &doubled[i..i + 3];
            if !START_CODONS.contains(&codon) {
                i += 3;
                continue;
            }
            let mut j = i + 3;
            while j + 3 <= doubled.len() {
                let stop = &doubled[j..j + 3];
                if STOP_CODONS.contains(&stop) {
                    let length = j + 3 - i;
                    if length >= min_length && length <= seq.len() && i < seq.len() {
                        let start = i % seq.len();
                        let end = (i + length) % seq.len();
                        if end != start && !orfs.iter().any(|o| o.start == start && o.end == end) {
                            orfs.push(Orf {
                                start,
                                end: if end == 0 { seq.len() } else { end },
                                frame: (frame + 1) as i8,
                                strand: Strand::Forward,
                                length,
                                sequence: doubled[i..j + 3].to_string(),
                            });
                        }
                    }
                    break;
                }
                j += 3;
            }
            i += 3;
        }
    }
}

fn push_orf(
    seq: &str,
    i: usize,
    end_exclusive: usize,
    frame: usize,
    strand: Strand,
    min_length: usize,
    orfs: &mut Vec<Orf>,
) {
    let length = end_exclusive - i;
    if length < min_length {
        return;
    }
    let (start, end) = if strand == Strand::Forward {
        (i, end_exclusive)
    } else {
        (seq.len() - end_exclusive, seq.len() - i)
    };
    orfs.push(Orf {
        start,
        end,
        frame: (frame + 1) as i8,
        strand,
        length,
        sequence: seq[i..end_exclusive].to_string(),
    });
}

pub fn orfs_to_features(orfs: &[Orf]) -> Vec<Feature> {
    orfs.iter()
        .enumerate()
        .map(|(idx, orf)| {
            let mut f = Feature::new(
                "CDS",
                orf.start,
                orf.end,
                orf.strand,
                format!("ORF{}", idx + 1),
            );
            f.qualifiers
                .insert("note".into(), format!("{} aa", orf.length / 3));
            f
        })
        .collect()
}